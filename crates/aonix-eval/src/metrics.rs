//! Structural metrics of a [`Circuit`] and how they are computed.

use aonix_core::circuit_model::{Circuit, GateKind};
use aonix_core::netlist::Netlist;

/// Configurable weights for the aggregate cost. All "lower is better".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CostWeights {
    /// Weight on the total gate count.
    pub gate: u64,
    /// Weight on the logical depth.
    pub depth: u64,
    /// Weight (penalty) on dead signals.
    pub dead_signal: u64,
    /// Weight (penalty) on the maximum fan-out.
    pub fan_out: u64,
}

impl Default for CostWeights {
    /// Gate count and depth weigh 1 each, dead signals are penalised heavily
    /// (they must be 0 in an official-active circuit), fan-out is not
    /// penalised by default.
    fn default() -> Self {
        Self {
            gate: 1,
            depth: 1,
            dead_signal: 10,
            fan_out: 0,
        }
    }
}

/// Structural quality metrics of a circuit. Pure function of the circuit's
/// topology, hence deterministic and reproducible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metrics {
    /// Total number of gates.
    pub gate_count_total: usize,
    /// Number of AND gates.
    pub and_count: usize,
    /// Number of OR gates.
    pub or_count: usize,
    /// Number of NOT gates.
    pub not_count: usize,
    /// Number of declared internal signals.
    pub signal_count: usize,
    /// Logical depth: the longest path, in gates, from an input port to an
    /// output port (0 if every output is a direct pass-through of an input).
    pub depth: usize,
    /// Declared internal signals not reachable backward from any output.
    pub dead_signals: usize,
    /// Maximum gate fan-in (1 for NOT, 2 for AND/OR in Phase 1).
    pub max_fan_in: usize,
    /// Maximum fan-out of any input port or internal signal (number of
    /// consumers: gate inputs plus output assignments).
    pub max_fan_out: usize,
    /// Number of internal signals consumed by two or more consumers — a
    /// proxy for subexpression sharing / reuse. Higher is better.
    pub shared_signal_count: usize,
    /// Weighted aggregate cost (see [`CostWeights`]). Lower is better.
    pub aggregate_cost: u64,
}

/// Evaluates `circuit` with the [default weights](CostWeights::default).
pub fn evaluate(circuit: &Circuit) -> Metrics {
    evaluate_with_weights(circuit, &CostWeights::default())
}

/// Evaluates `circuit`, using `weights` for the aggregate cost only (every
/// other metric is independent of the weights).
pub fn evaluate_with_weights(circuit: &Circuit, weights: &CostWeights) -> Metrics {
    let mut and_count = 0;
    let mut or_count = 0;
    let mut not_count = 0;
    for gate in circuit.gates() {
        match gate.kind() {
            GateKind::And => and_count += 1,
            GateKind::Or => or_count += 1,
            GateKind::Not => not_count += 1,
        }
    }
    let gate_count_total = and_count + or_count + not_count;

    // Everything about the shape of the graph comes from the compiled form.
    let netlist = Netlist::new(circuit);
    let inputs = netlist.input_count();
    let depth = netlist
        .outputs()
        .iter()
        .map(|&node| netlist.levels()[node])
        .max()
        .unwrap_or(0);
    // Each live gate node is one signal that reaches an output.
    let live_signals = netlist.live()[inputs..]
        .iter()
        .filter(|&&live| live)
        .count();
    let dead_signals = circuit.signal_count() - live_signals;
    let max_fan_out = netlist.fan_out().iter().copied().max().unwrap_or(0);
    let shared_signal_count = netlist.fan_out()[inputs..]
        .iter()
        .filter(|&&readers| readers >= 2)
        .count();

    let max_fan_in = circuit
        .gates()
        .map(|gate| gate.inputs().len())
        .max()
        .unwrap_or(0);

    let aggregate_cost = weights.gate * gate_count_total as u64
        + weights.depth * depth as u64
        + weights.dead_signal * dead_signals as u64
        + weights.fan_out * max_fan_out as u64;

    Metrics {
        gate_count_total,
        and_count,
        or_count,
        not_count,
        signal_count: circuit.signal_count(),
        depth,
        dead_signals,
        max_fan_in,
        max_fan_out,
        shared_signal_count,
        aggregate_cost,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aonix_core::circuit_model::{
        CircuitBuilder, Gate, GateIdentifier, GateKind, Port, PortIdentifier, PortRole, Signal,
        SignalIdentifier, SignalReference,
    };

    fn inverter() -> aonix_core::circuit_model::Circuit {
        let mut builder = CircuitBuilder::new();
        builder
            .add_input_port(Port::new(
                PortIdentifier::new("data_input").unwrap(),
                PortRole::Input,
                None,
                None,
                None,
            ))
            .unwrap();
        builder
            .add_output_port(Port::new(
                PortIdentifier::new("data_output").unwrap(),
                PortRole::Output,
                None,
                None,
                None,
            ))
            .unwrap();
        builder
            .add_signal(Signal::new(
                SignalIdentifier::new("inner").unwrap(),
                None,
                None,
            ))
            .unwrap();
        builder
            .add_gate(
                Gate::new(
                    GateIdentifier::new("g_not").unwrap(),
                    GateKind::Not,
                    vec![SignalReference::Port(
                        PortIdentifier::new("data_input").unwrap(),
                    )],
                    SignalIdentifier::new("inner").unwrap(),
                )
                .unwrap(),
            )
            .unwrap();
        builder
            .assign_output(
                PortIdentifier::new("data_output").unwrap(),
                SignalReference::InternalSignal(SignalIdentifier::new("inner").unwrap()),
            )
            .unwrap();
        builder.finish().unwrap()
    }

    #[test]
    fn inverter_metrics_are_minimal() {
        let metrics = evaluate(&inverter());
        assert_eq!(metrics.gate_count_total, 1);
        assert_eq!(metrics.not_count, 1);
        assert_eq!(metrics.and_count, 0);
        assert_eq!(metrics.or_count, 0);
        assert_eq!(metrics.depth, 1);
        assert_eq!(metrics.dead_signals, 0);
        assert_eq!(metrics.max_fan_in, 1);
        assert_eq!(metrics.signal_count, 1);
    }

    #[test]
    fn evaluation_is_reproducible() {
        let circuit = inverter();
        assert_eq!(evaluate(&circuit), evaluate(&circuit));
    }
}
