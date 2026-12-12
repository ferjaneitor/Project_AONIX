//! Exhaustive verification of a [`Circuit`] against a [`Specification`].

use aonix_core::circuit_model::{Bit, Circuit, InputVector};
use aonix_core::netlist::Netlist;
use aonix_sim::simulation::{
    eval_block, exhaustive_blocks, lane_bits, simulate_batch, MAX_EXHAUSTIVE_INPUT_BITS,
};

use crate::report::{Decision, FailingCase, VerificationReport, VerifyError};
use crate::spec::{ReferenceFunction, Specification, TruthTable};

/// Verifies `circuit` against `spec`, returning a binary [`VerificationReport`].
///
/// - Against a [`TruthTable`], every declared row is checked (so a partial
///   table verifies exactly the cases it lists).
/// - Against a [`ReferenceFunction`], every one of the 2ⁿ inputs is
///   enumerated and compared.
///
/// # Errors
///
/// Returns a [`VerifyError`] precondition failure when the spec's arity does
/// not match the circuit, when an exhaustive run would exceed
/// [`MAX_EXHAUSTIVE_INPUT_BITS`], or when the simulator itself errors.
pub fn verify(
    circuit: &Circuit,
    spec: &Specification,
) -> Result<VerificationReport, VerifyError> {
    match spec {
        Specification::TruthTable(table) => verify_truth_table(circuit, table),
        Specification::ReferenceFunction(function) => verify_reference_function(circuit, function),
    }
}

/// Verifies `circuit` against `spec` on an **explicit set of inputs** (used
/// by the scalable test suites of `aonix-test`: edge cases, random samples,
/// regression). Inputs the spec does not cover are skipped (not counted).
///
/// # Errors
///
/// Same precondition failures as [`verify`] (arity mismatch, simulation
/// error). Does not check for exhaustiveness — the caller chooses the inputs.
pub fn verify_inputs(
    circuit: &Circuit,
    spec: &Specification,
    inputs: &[Vec<bool>],
) -> Result<VerificationReport, VerifyError> {
    check_arity(circuit, spec.input_arity(), spec.output_arity())?;
    let cases = inputs
        .iter()
        .filter_map(|input| Some((input.clone(), spec.expected_output(input)?)))
        .collect();
    run_cases(circuit, cases)
}

fn verify_truth_table(
    circuit: &Circuit,
    table: &TruthTable,
) -> Result<VerificationReport, VerifyError> {
    check_arity(circuit, table.input_arity(), table.output_arity())?;
    let cases = table
        .rows()
        .map(|(input, expected)| (input.clone(), expected.clone()))
        .collect();
    run_cases(circuit, cases)
}

/// Simulates every `(input, expected output)` pair and reports the mismatches.
fn run_cases(
    circuit: &Circuit,
    cases: Vec<(Vec<bool>, Vec<bool>)>,
) -> Result<VerificationReport, VerifyError> {
    let vectors: Vec<InputVector> = cases
        .iter()
        .map(|(input, _)| InputVector::new(input.iter().map(|&bit| Bit(bit)).collect()))
        .collect();
    let outputs = simulate_batch(circuit, &vectors).map_err(VerifyError::Simulation)?;
    let cases_evaluated = cases.len();
    let failing_cases = cases
        .into_iter()
        .zip(outputs)
        .filter_map(|((input, expected), output)| {
            let produced: Vec<bool> = output.as_slice().iter().map(|bit| bit.is_one()).collect();
            (produced != expected).then_some(FailingCase {
                input,
                expected,
                produced,
            })
        })
        .collect();
    Ok(finish(cases_evaluated, failing_cases))
}

fn verify_reference_function(
    circuit: &Circuit,
    function: &ReferenceFunction,
) -> Result<VerificationReport, VerifyError> {
    check_arity(circuit, function.input_arity(), function.output_arity())?;
    let input_count = circuit.input_count();
    if input_count > MAX_EXHAUSTIVE_INPUT_BITS {
        return Err(VerifyError::NotExhaustivelyVerifiable {
            inputs: input_count,
            max: MAX_EXHAUSTIVE_INPUT_BITS,
        });
    }

    let netlist = Netlist::new(circuit);
    let mut failing_cases = Vec::new();
    for (words, lanes) in exhaustive_blocks(input_count) {
        let outputs = eval_block(&netlist, &words);
        for lane in 0..lanes {
            let input: Vec<bool> = lane_bits(&words, lane).collect();
            let expected = function.evaluate(&input);
            let produced: Vec<bool> = lane_bits(&outputs, lane).collect();
            if produced != expected {
                failing_cases.push(FailingCase {
                    input,
                    expected,
                    produced,
                });
            }
        }
    }
    Ok(finish(1 << input_count, failing_cases))
}

fn check_arity(circuit: &Circuit, input_arity: usize, output_arity: usize) -> Result<(), VerifyError> {
    if circuit.input_count() != input_arity {
        return Err(VerifyError::InputArityMismatch {
            circuit: circuit.input_count(),
            spec: input_arity,
        });
    }
    if circuit.output_count() != output_arity {
        return Err(VerifyError::OutputArityMismatch {
            circuit: circuit.output_count(),
            spec: output_arity,
        });
    }
    Ok(())
}

fn finish(cases_evaluated: usize, failing_cases: Vec<FailingCase>) -> VerificationReport {
    let decision = if failing_cases.is_empty() {
        Decision::Pass
    } else {
        Decision::Fail
    };
    VerificationReport {
        decision,
        cases_evaluated,
        failing_cases,
    }
}
