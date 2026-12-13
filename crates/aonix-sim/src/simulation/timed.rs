//! The physics of the computer levels (`docs/proyecto/diseno-computadora.md`
//! §6): at instant `t + 1` every gate takes the value of its inputs at `t`;
//! feedback wires copy their output port to their input port at once; at
//! `t = 0` everything is 0. Energy counts the changes of gate outputs.
//!
//! Only what changed is looked at again, so a large memory that does nothing
//! costs nothing.

use aonix_core::circuit_model::{Circuit, GateKind, Port};
use aonix_core::netlist::Netlist;

use super::temporal::TemporalError;

/// A circuit running through time, one unit per tick.
#[derive(Debug, Clone)]
pub struct Timed {
    netlist: Netlist,
    /// Gates that read node `n`: `readers[reader_start[n]..reader_start[n + 1]]`,
    /// all in one block for speed.
    reader_start: Vec<usize>,
    readers: Vec<usize>,
    /// Input ports each node feeds through a wire, by way of an output port.
    feeds: Vec<Vec<usize>>,
    /// Whether a wire drives each input port.
    wired: Vec<bool>,
    /// The output port whose wire drives each input port.
    driver: Vec<Option<usize>>,
    wired_inputs: Vec<usize>,
    external: Vec<usize>,
    values: Vec<bool>,
    /// Gates to look at in the next tick.
    pending: Vec<usize>,
    queued: Vec<bool>,
    /// Buffers kept between ticks so that a tick allocates nothing.
    looked: Vec<usize>,
    changes: Vec<(usize, bool)>,
    copies: Vec<usize>,
    time: u64,
    energy: u64,
}

fn position(ports: &[Port], name: &str, kind: &'static str) -> Result<usize, TemporalError> {
    ports
        .iter()
        .position(|port| port.identifier.as_str() == name)
        .ok_or_else(|| TemporalError::UnknownPort {
            kind,
            name: name.to_string(),
        })
}

impl Timed {
    /// Powers the circuit on: every value is 0 and every gate is about to look
    /// at its inputs.
    ///
    /// # Errors
    ///
    /// A wire that names a port the circuit does not have, two wires into one
    /// input, or a loop of wires that goes through no gate.
    pub fn new(circuit: &Circuit, wires: &[(&str, &str)]) -> Result<Self, TemporalError> {
        let netlist = Netlist::new(circuit);
        let inputs = netlist.input_count();
        let mut wired = vec![false; inputs];
        // The output port that drives each input, if any.
        let mut driver = vec![None; inputs];
        let mut feeds = vec![Vec::new(); netlist.node_count()];
        for &(from, to) in wires {
            let output = position(circuit.outputs_in_order(), from, "output")?;
            let input = position(circuit.inputs_in_order(), to, "input")?;
            if std::mem::replace(&mut wired[input], true) {
                return Err(TemporalError::WiredTwice(to.to_string()));
            }
            driver[input] = Some(output);
            feeds[netlist.outputs()[output]].push(input);
        }
        // From each wired input, back through outputs fed straight by inputs:
        // coming back without meeting a gate is a loop that means nothing.
        for start in 0..inputs {
            let mut at = start;
            for _ in 0..=inputs {
                let Some(output) = driver[at] else { break };
                let source = netlist.outputs()[output];
                if source >= inputs {
                    break;
                }
                if source == start {
                    let name = circuit.outputs_in_order()[output].identifier.as_str();
                    return Err(TemporalError::LoopWithoutGate(name.to_string()));
                }
                at = source;
            }
        }
        let mut by_node = vec![Vec::new(); netlist.node_count()];
        for (gate, operands) in netlist.gates().iter().enumerate() {
            by_node[operands.a].push(gate);
            if operands.b != operands.a {
                by_node[operands.b].push(gate);
            }
        }
        let mut reader_start = Vec::with_capacity(by_node.len() + 1);
        let mut readers = Vec::new();
        for gates in &by_node {
            reader_start.push(readers.len());
            readers.extend_from_slice(gates);
        }
        reader_start.push(readers.len());
        let gates = netlist.gates().len();
        let node_count = netlist.node_count();
        Ok(Self {
            reader_start,
            readers,
            feeds,
            wired_inputs: (0..inputs).filter(|&input| wired[input]).collect(),
            external: (0..inputs).filter(|&input| !wired[input]).collect(),
            wired,
            driver,
            values: vec![false; node_count],
            pending: (0..gates).collect(),
            queued: vec![true; gates],
            looked: Vec::new(),
            changes: Vec::new(),
            copies: Vec::new(),
            time: 0,
            energy: 0,
            netlist,
        })
    }

    fn schedule_readers(&mut self, node: usize) {
        for at in self.reader_start[node]..self.reader_start[node + 1] {
            let gate = self.readers[at];
            if !self.queued[gate] {
                self.queued[gate] = true;
                self.pending.push(gate);
            }
        }
    }

    /// `node` now holds `value`: its readers look again next tick, and the
    /// wires it drives copy it now.
    fn changed(&mut self, node: usize, value: bool) {
        self.values[node] = value;
        self.schedule_readers(node);
        if self.feeds[node].is_empty() {
            return;
        }
        let mut copies = std::mem::take(&mut self.copies);
        copies.extend_from_slice(&self.feeds[node]);
        while let Some(input) = copies.pop() {
            if self.values[input] != value {
                self.values[input] = value;
                self.schedule_readers(input);
                copies.extend_from_slice(&self.feeds[input]);
            }
        }
        self.copies = copies;
    }

    /// Sets input port number `input`.
    ///
    /// # Panics
    ///
    /// If a wire drives that input: only the circuit moves it.
    pub fn set_input(&mut self, input: usize, value: bool) {
        assert!(!self.wired[input], "input {input} is driven by a wire");
        if self.values[input] != value {
            self.changed(input, value);
        }
    }

    pub fn input(&self, input: usize) -> bool {
        self.values[input]
    }

    pub fn output(&self, output: usize) -> bool {
        self.values[self.netlist.outputs()[output]]
    }

    pub fn outputs(&self) -> Vec<bool> {
        self.netlist
            .outputs()
            .iter()
            .map(|&node| self.values[node])
            .collect()
    }

    fn value_of(&self, gate: usize) -> bool {
        let operands = self.netlist.gates()[gate];
        let (a, b) = (self.values[operands.a], self.values[operands.b]);
        match operands.kind {
            GateKind::And => a & b,
            GateKind::Or => a | b,
            GateKind::Not => !a,
        }
    }

    /// One unit of time. Returns how many gates changed.
    pub fn tick(&mut self) -> usize {
        self.time += 1;
        let mut looked = std::mem::take(&mut self.looked);
        std::mem::swap(&mut looked, &mut self.pending);
        let mut changes = std::mem::take(&mut self.changes);
        let inputs = self.netlist.input_count();
        // Every gate reads the values of the previous instant.
        for &gate in &looked {
            self.queued[gate] = false;
            let value = self.value_of(gate);
            if value != self.values[inputs + gate] {
                changes.push((inputs + gate, value));
            }
        }
        let count = changes.len();
        self.energy += count as u64;
        for &(node, value) in &changes {
            self.changed(node, value);
        }
        changes.clear();
        looked.clear();
        self.changes = changes;
        self.looked = looked;
        count
    }

    /// Whether nothing would change in the next tick.
    pub fn calm(&self) -> bool {
        self.pending.is_empty()
    }

    /// Ticks until calm and says how many it took.
    ///
    /// # Errors
    ///
    /// [`TemporalError::DoesNotSettle`] if still moving after `limit` ticks.
    pub fn settle(&mut self, limit: u64) -> Result<u64, TemporalError> {
        let mut taken = 0;
        while !self.calm() {
            if taken == limit {
                return Err(TemporalError::DoesNotSettle);
            }
            self.tick();
            taken += 1;
        }
        Ok(taken)
    }

    /// Puts every gate at its calm value for the inputs it has now, without
    /// time passing and without energy. A wire whose output then disagrees
    /// with its input copies it, and the circuit goes on from there.
    pub fn recompute(&mut self) {
        let inputs = self.netlist.input_count();
        for gate in std::mem::take(&mut self.pending) {
            self.queued[gate] = false;
        }
        // Gates come after what they read.
        for gate in 0..self.netlist.gates().len() {
            self.values[inputs + gate] = self.value_of(gate);
        }
        for input in self.wired_inputs.clone() {
            if let Some(output) = self.driver[input] {
                let value = self.output(output);
                if self.values[input] != value {
                    self.values[input] = value;
                    self.schedule_readers(input);
                }
            }
        }
    }

    /// Gives the input ports at `ports` the matching `values`, wired ones
    /// included, and puts every gate at its calm value (see
    /// [`Timed::recompute`]). For going back to a saved state.
    ///
    /// # Panics
    ///
    /// If the two slices differ in length.
    pub fn load(&mut self, ports: &[usize], values: &[bool]) {
        assert_eq!(ports.len(), values.len(), "one value per port");
        for (&input, &value) in ports.iter().zip(values) {
            self.values[input] = value;
        }
        self.recompute();
    }

    /// Units of time since power-on.
    pub fn time(&self) -> u64 {
        self.time
    }

    /// Changes of gate outputs since power-on.
    pub fn energy(&self) -> u64 {
        self.energy
    }

    /// Inputs plus gates.
    pub fn node_count(&self) -> usize {
        self.netlist.node_count()
    }

    /// Positions, among the input ports, of the ones wires drive.
    pub fn wired_inputs(&self) -> &[usize] {
        &self.wired_inputs
    }

    /// Positions, among the input ports, of the ones the caller drives.
    pub fn external_ports(&self) -> &[usize] {
        &self.external
    }
}
