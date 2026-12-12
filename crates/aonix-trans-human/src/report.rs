//! What went wrong, what was optimized and why a version was replaced.

use std::cmp::Ordering;
use std::fmt::Write;

use aonix_core::circuit_model::{Circuit, Port};
use aonix_core::netlist::Netlist;
use aonix_eval::{Criterion, DEFAULT_RANKING, Metrics, compare, evaluate};
use aonix_opt::{OptReport, StepOutcome, TransformId};
use aonix_verify::{FailingCase, Guarantee, compare_behaviour};

use crate::behaviour::plural;
use crate::why::why;

fn bits(values: &[bool]) -> String {
    values
        .iter()
        .map(|&bit| if bit { '1' } else { '0' })
        .collect()
}

/// Why each wrong output of `case` came out wrong, and which gates to suspect.
///
/// # Panics
///
/// If `case` does not match the interface of `circuit`.
pub fn explain_failure(circuit: &Circuit, case: &FailingCase) -> String {
    let named = |ports: &[Port], values: &[bool]| {
        ports
            .iter()
            .zip(values)
            .map(|(port, &value)| format!("{}={}", port.identifier.as_str(), u8::from(value)))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut text = format!("With {}:", named(circuit.inputs_in_order(), &case.input));
    let mut wrong = Vec::new();
    let mut right = Vec::new();
    for (at, port) in circuit.outputs_in_order().iter().enumerate() {
        if case.expected[at] == case.produced[at] {
            right.push(at);
            continue;
        }
        wrong.push(at);
        let _ = write!(
            text,
            "\n`{}` is {} but {} was expected.",
            port.identifier.as_str(),
            u8::from(case.produced[at]),
            u8::from(case.expected[at])
        );
        for step in why(circuit, &case.input, at).steps {
            let _ = write!(text, "\n  {step}");
        }
    }
    let netlist = Netlist::new(circuit);
    let cone = |outputs: &[usize]| netlist.cone(outputs.iter().map(|&at| netlist.outputs()[at]));
    let (behind_wrong, behind_right) = (cone(&wrong), cone(&right));
    let suspects: Vec<&str> = (netlist.input_count()..netlist.node_count())
        .filter(|&node| behind_wrong[node] && !behind_right[node])
        .map(|node| netlist.gate_ids()[node - netlist.input_count()].as_str())
        .collect();
    if suspects.is_empty() {
        text.push_str("\nNo gate belongs only to the wrong output(s).");
    } else {
        let _ = write!(
            text,
            "\nGates that only feed the wrong output(s): {}.",
            suspects.join(", ")
        );
    }
    text
}

fn action(transform: TransformId) -> &'static str {
    match transform {
        TransformId::DeadSignalElimination => "removed gates no output uses",
        TransformId::DoubleNegationElimination => "removed a double negation",
        TransformId::Idempotence => "removed a gate that combined a signal with itself",
        TransformId::CommonSubexpressionElimination => "merged two gates that computed the same",
        TransformId::RedundantGateElimination => "reused a signal that already had that value",
        TransformId::DeMorganPull => "turned two negations into one (De Morgan)",
        TransformId::FactorAndOutOfOr => "took a shared AND operand out of an OR",
        TransformId::FactorOrOutOfAnd => "took a shared OR operand out of an AND",
        TransformId::Reassociation => "rebalanced a chain to make it shallower",
    }
}

/// What the optimizer did to a circuit and how sure it is of the result.
pub fn explain_optimization(report: &OptReport) -> String {
    let (before, after) = (&report.metrics_initial, &report.metrics_final);
    let mut text = if report.improved {
        format!(
            "From {} to {} (depth {} to {}).",
            plural(before.gate_count_total, "gate"),
            plural(after.gate_count_total, "gate"),
            before.depth,
            after.depth
        )
    } else {
        format!(
            "Nothing could be improved: still {}.",
            plural(before.gate_count_total, "gate")
        )
    };
    let mut discarded = 0;
    for step in &report.log {
        if step.outcome != StepOutcome::Accepted {
            discarded += 1;
            continue;
        }
        let _ = write!(
            text,
            "\n- {} ({}): {} to {} gates",
            action(step.transform),
            step.transform.canonical_id(),
            step.metrics_before.gate_count_total,
            step.metrics_after.gate_count_total
        );
    }
    if discarded > 0 {
        let _ = write!(
            text,
            "\n{} did not help.",
            plural(discarded, "other attempt")
        );
    }
    match report.guarantee {
        Guarantee::Exhaustive => {
            text.push_str("\nThe result was compared with the original on every input.");
        }
        Guarantee::Sampled { vectors } => {
            let _ = write!(
                text,
                "\nIt was compared on {vectors} sampled inputs, not on every input."
            );
        }
    }
    text
}

fn measure(criterion: Criterion, metrics: &Metrics) -> (&'static str, u64) {
    let (name, value) = match criterion {
        Criterion::GateCount => ("gate count", metrics.gate_count_total),
        Criterion::Depth => ("depth", metrics.depth),
        Criterion::DeadSignals => ("unused signals", metrics.dead_signals),
        Criterion::FanOutMax => ("largest fan-out", metrics.max_fan_out),
        Criterion::Reuse => ("shared signals", metrics.shared_signal_count),
        Criterion::AggregateCost => return ("aggregate cost", metrics.aggregate_cost),
    };
    (name, value as u64)
}

/// Why `new` ranks above (or below) `old`, and whether they behave the same.
pub fn explain_replacement(old: &Circuit, new: &Circuit) -> String {
    let (before, after) = (evaluate(old), evaluate(new));
    let decided = DEFAULT_RANKING.iter().find_map(|&criterion| {
        let ordering = compare(&after, &before, &[criterion]);
        (ordering != Ordering::Equal).then_some((criterion, ordering))
    });
    let mut text = match decided {
        None => "Tied: no criterion of the ranking tells them apart.".to_string(),
        Some((criterion, ordering)) => {
            let (name, new_value) = measure(criterion, &after);
            let (_, old_value) = measure(criterion, &before);
            let verdict = if ordering == Ordering::Less {
                "wins"
            } else {
                "is worse"
            };
            format!("The new version {verdict} on {name}: {new_value} against {old_value}.")
        }
    };
    match compare_behaviour(old, new) {
        Ok((Guarantee::Exhaustive, None)) => {
            text.push_str(" It has the same behaviour on every input.");
        }
        Ok((Guarantee::Sampled { vectors }, None)) => {
            let _ = write!(
                text,
                " It has the same behaviour on {vectors} sampled inputs."
            );
        }
        Ok((_, Some(input))) => {
            let _ = write!(
                text,
                " They do not behave the same: see input {}.",
                bits(&input)
            );
        }
        Err(error) => {
            let _ = write!(text, " They cannot be compared: {error}.");
        }
    }
    text
}
