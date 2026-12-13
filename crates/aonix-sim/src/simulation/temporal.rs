//! Sequential circuits: an acyclic circuit closed by **feedback wires**, each
//! from an output port to an input port (`docs/subsistemas/simulador/temporal.md`).
//! There is no memory element: latches and flip-flops come out of the gates.

use aonix_core::circuit_model::Circuit;
use aonix_core::netlist::Netlist;
use thiserror::Error;

use super::eval_block;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TemporalError {
    #[error("there is no {kind} port {name:?}")]
    UnknownPort { kind: &'static str, name: String },
    #[error("two wires drive input port {0:?}")]
    WiredTwice(String),
    #[error("expected {expected} external input(s), got {given}")]
    Arity { expected: usize, given: usize },
    #[error("the circuit does not settle: its loop has no stable value")]
    DoesNotSettle,
    #[error("too many external inputs to try every one")]
    TooWide,
    #[error("the loop through output {0:?} goes through no gate")]
    LoopWithoutGate(String),
}

/// A circuit running through time. Every wire starts at 0.
#[derive(Debug, Clone)]
pub struct Sequential {
    netlist: Netlist,
    /// (output port, input port) of each wire, in the declared order.
    wires: Vec<(usize, usize)>,
    /// Input ports no wire drives, in port order.
    external: Vec<usize>,
    /// The value of every input port right now.
    inputs: Vec<u64>,
}

impl Sequential {
    /// # Errors
    ///
    /// A wire that names a port the circuit does not have, or two wires into
    /// the same input.
    pub fn new(circuit: &Circuit, wires: &[(&str, &str)]) -> Result<Self, TemporalError> {
        let position = |ports: &[aonix_core::circuit_model::Port], name: &str, kind| {
            ports
                .iter()
                .position(|port| port.identifier.as_str() == name)
                .ok_or_else(|| TemporalError::UnknownPort {
                    kind,
                    name: name.to_string(),
                })
        };
        let mut connected = Vec::with_capacity(wires.len());
        let mut driven = vec![false; circuit.input_count()];
        for &(from, to) in wires {
            let output = position(circuit.outputs_in_order(), from, "output")?;
            let input = position(circuit.inputs_in_order(), to, "input")?;
            if std::mem::replace(&mut driven[input], true) {
                return Err(TemporalError::WiredTwice(to.to_string()));
            }
            connected.push((output, input));
        }
        Ok(Self {
            netlist: Netlist::new(circuit),
            wires: connected,
            external: (0..circuit.input_count())
                .filter(|&input| !driven[input])
                .collect(),
            inputs: vec![0; circuit.input_count()],
        })
    }

    /// How many inputs the caller provides at each step.
    pub fn external_inputs(&self) -> usize {
        self.external.len()
    }

    /// Positions, among the input ports, of the external ones.
    pub fn external_ports(&self) -> &[usize] {
        &self.external
    }

    /// The values held by the wires.
    pub fn state(&self) -> Vec<bool> {
        self.wires
            .iter()
            .map(|&(_, input)| self.inputs[input] == 1)
            .collect()
    }

    /// Puts the wires back to values returned by [`Sequential::state`].
    ///
    /// # Panics
    ///
    /// If `state` does not hold one value per wire.
    pub fn set_state(&mut self, state: &[bool]) {
        assert_eq!(state.len(), self.wires.len(), "one value per wire");
        for (&(_, input), &value) in self.wires.iter().zip(state) {
            self.inputs[input] = u64::from(value);
        }
    }

    /// Applies the external inputs and lets the loops settle, wire by wire in
    /// their order. Returns every output.
    ///
    /// # Errors
    ///
    /// The wrong number of inputs, or a loop that never settles.
    pub fn step(&mut self, external: &[bool]) -> Result<Vec<bool>, TemporalError> {
        if external.len() != self.external.len() {
            return Err(TemporalError::Arity {
                expected: self.external.len(),
                given: external.len(),
            });
        }
        for (&input, &value) in self.external.iter().zip(external) {
            self.inputs[input] = u64::from(value);
        }
        for _ in 0..2 * self.wires.len() + 4 {
            let mut changed = false;
            for &(output, input) in &self.wires {
                let value = eval_block(&self.netlist, &self.inputs)[output] & 1;
                changed |= self.inputs[input] != value;
                self.inputs[input] = value;
            }
            if !changed {
                let outputs = eval_block(&self.netlist, &self.inputs);
                return Ok(outputs.into_iter().map(|word| word & 1 == 1).collect());
            }
        }
        Err(TemporalError::DoesNotSettle)
    }
}
