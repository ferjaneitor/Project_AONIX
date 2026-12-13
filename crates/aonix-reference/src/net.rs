//! Builds a circuit gate by gate with names chosen for you, and closes loops
//! with feedback wires.

use aonix_core::circuit_model::{
    AonixResult, CircuitBuilder, Gate, GateIdentifier, GateKind, Port, PortIdentifier, PortRole,
    Signal, SignalIdentifier, SignalReference,
};
use aonix_core::format::aoncir::{CircuitDocument, Temporal, Wire};

/// A value in the circuit: an input port or the output of a gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sig(usize);

fn reserved(name: &str) -> bool {
    ["net_", "gate_", "loop"]
        .iter()
        .any(|prefix| name.starts_with(prefix))
}

#[derive(Debug, Clone)]
enum Source {
    Input(String),
    Gate(String),
}

/// A loop to close: the value it carries is read from `Sig` before it is
/// known.
#[must_use = "a loop that is never closed leaves an input nobody drives"]
#[derive(Debug)]
pub struct Feedback {
    name: String,
}

impl Feedback {
    /// Says what the loop carries: an output port and its wire back.
    pub fn close(self, net: &mut Net, value: Sig) {
        net.outputs.push((self.name.clone(), value));
        net.wires.push(self.name);
    }
}

/// A circuit being built.
#[derive(Debug, Default)]
pub struct Net {
    sources: Vec<Source>,
    inputs: Vec<String>,
    gates: Vec<(GateKind, Vec<Sig>, String)>,
    outputs: Vec<(String, Sig)>,
    /// Output ports that feed `<name>_previous`.
    wires: Vec<String>,
    loops: usize,
}

impl Net {
    pub fn new() -> Self {
        Self::default()
    }

    /// An input port the world drives. Names starting with `net_`, `gate_`
    /// or `loop` are taken by the builder.
    pub fn input(&mut self, name: &str) -> Sig {
        assert!(
            !reserved(name) || name.ends_with("_previous"),
            "{name} is reserved"
        );
        self.inputs.push(name.to_string());
        self.sources.push(Source::Input(name.to_string()));
        Sig(self.sources.len() - 1)
    }

    fn gate(&mut self, kind: GateKind, inputs: Vec<Sig>) -> Sig {
        let name = format!("net_{}", self.gates.len());
        self.gates.push((kind, inputs, name.clone()));
        self.sources.push(Source::Gate(name));
        Sig(self.sources.len() - 1)
    }

    pub fn and(&mut self, a: Sig, b: Sig) -> Sig {
        self.gate(GateKind::And, vec![a, b])
    }

    pub fn or(&mut self, a: Sig, b: Sig) -> Sig {
        self.gate(GateKind::Or, vec![a, b])
    }

    pub fn not(&mut self, a: Sig) -> Sig {
        self.gate(GateKind::Not, vec![a])
    }

    /// An output port. They come first, in order; the ports of loops after.
    pub fn output(&mut self, name: &str, value: Sig) {
        assert!(!reserved(name), "{name} is reserved");
        self.outputs.push((name.to_string(), value));
    }

    /// A value read back through a wire: the `Sig` is what the loop held a
    /// moment ago, and [`Feedback::close`] says what it holds now.
    pub fn loop_back(&mut self) -> (Sig, Feedback) {
        let name = format!("loop{}", self.loops);
        self.loops += 1;
        let previous = self.input(&format!("{name}_previous"));
        (previous, Feedback { name })
    }

    /// Gates so far.
    pub fn gate_count(&self) -> usize {
        self.gates.len()
    }

    fn reference(&self, value: Sig) -> AonixResult<SignalReference> {
        Ok(match &self.sources[value.0] {
            Source::Input(name) => SignalReference::Port(PortIdentifier::new(name.clone())?),
            Source::Gate(name) => {
                SignalReference::InternalSignal(SignalIdentifier::new(name.clone())?)
            }
        })
    }

    /// The finished circuit with its wires.
    ///
    /// # Panics
    ///
    /// If the circuit is not valid, which is a bug of the code that built it.
    pub fn finish(self) -> CircuitDocument {
        self.build().expect("a circuit built by Net is valid")
    }

    fn build(mut self) -> AonixResult<CircuitDocument> {
        // The outputs asked for first, the ports of loops after them.
        self.outputs
            .sort_by_key(|(name, _)| self.wires.contains(name));
        let port = |name: &str, role| -> AonixResult<Port> {
            Ok(Port::new(
                PortIdentifier::new(name)?,
                role,
                None,
                None,
                None,
            ))
        };
        let mut builder = CircuitBuilder::new();
        for name in &self.inputs {
            builder.add_input_port(port(name, PortRole::Input)?)?;
        }
        for (name, _) in &self.outputs {
            builder.add_output_port(port(name, PortRole::Output)?)?;
        }
        for (kind, inputs, name) in &self.gates {
            builder.add_signal(Signal::new(
                SignalIdentifier::new(name.clone())?,
                None,
                None,
            ))?;
            let inputs = inputs
                .iter()
                .map(|&input| self.reference(input))
                .collect::<AonixResult<Vec<_>>>()?;
            builder.add_gate(Gate::new(
                GateIdentifier::new(format!("gate_{}", &name["net_".len()..]))?,
                *kind,
                inputs,
                SignalIdentifier::new(name.clone())?,
            )?)?;
        }
        for (name, value) in &self.outputs {
            builder.assign_output(PortIdentifier::new(name.clone())?, self.reference(*value)?)?;
        }
        let temporal = (!self.wires.is_empty()).then(|| Temporal {
            feedback: self
                .wires
                .iter()
                .map(|name| Wire {
                    from: name.clone(),
                    to: format!("{name}_previous"),
                })
                .collect(),
        });
        Ok(CircuitDocument {
            temporal,
            ..CircuitDocument::from(builder.finish()?)
        })
    }
}
