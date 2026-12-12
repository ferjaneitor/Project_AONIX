//! Exhaustive verification of a [`Circuit`] against a [`Specification`].

use std::collections::BTreeSet;

use aonix_core::circuit_model::{Bit, Circuit, InputVector};
use aonix_core::format::aoncir::CircuitDocument;
use aonix_core::netlist::Netlist;
use aonix_sim::simulation::{
    MAX_EXHAUSTIVE_INPUT_BITS, eval_block, exhaustive_blocks, lane_bits, simulate_batch,
};

use crate::generators::{edge_cases, random};
use crate::report::{Decision, FailingCase, Guarantee, VerificationReport, VerifyError};
use crate::spec::{Coverage, Specification, TruthTable};

/// Verifies `circuit` against `spec`, returning a binary [`VerificationReport`].
///
/// - Against a [`TruthTable`], every row is checked. A table with rows missing
///   must declare itself partial, and the report says so.
/// - Against a [`crate::ReferenceFunction`] or a reference circuit, every one
///   of the 2ⁿ inputs is enumerated and compared.
///
/// # Errors
///
/// Returns a [`VerifyError`] precondition failure when the spec's arity does
/// not match the circuit, when an exhaustive run would exceed
/// [`MAX_EXHAUSTIVE_INPUT_BITS`], or when the simulator itself errors.
pub fn verify(circuit: &Circuit, spec: &Specification) -> Result<VerificationReport, VerifyError> {
    match spec {
        Specification::TruthTable(table) => verify_truth_table(circuit, table),
        Specification::ReferenceFunction(function) => {
            check_arity(circuit, function.input_arity(), function.output_arity())?;
            verify_exhaustively(circuit, |words, lanes, _| {
                let expected = (0..lanes)
                    .map(|lane| function.evaluate(&lane_bits(words, lane).collect::<Vec<_>>()))
                    .collect();
                Some(expected)
            })
        }
        Specification::ReferenceCircuit(reference) => {
            check_arity(circuit, reference.input_count(), reference.output_count())?;
            let reference = Netlist::new(reference);
            verify_exhaustively(circuit, |words, lanes, produced| {
                let wanted = eval_block(&reference, words);
                // A block that matches word for word needs no unpacking.
                (wanted != produced).then(|| {
                    (0..lanes)
                        .map(|lane| lane_bits(&wanted, lane).collect())
                        .collect()
                })
            })
        }
    }
}

/// Verifies `circuit` against `spec` on an **explicit set of inputs** (used
/// by the scalable test suites of [`crate::suite`]: edge cases, random samples,
/// regression). Inputs a partial table does not cover are not counted, and the
/// report's coverage is complete only if every input was evaluated.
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
    let expected: Vec<Option<Vec<bool>>> = match spec {
        // One batch: simulating the reference vector by vector would recompile it.
        Specification::ReferenceCircuit(reference) => simulate_batch(reference, &vectors(inputs))
            .map_err(VerifyError::Simulation)?
            .iter()
            .map(|output| Some(output.as_slice().iter().map(|bit| bit.is_one()).collect()))
            .collect(),
        Specification::TruthTable(table) => {
            require_declared_rows(table)?;
            inputs
                .iter()
                .map(|input| spec.expected_output(input))
                .collect()
        }
        Specification::ReferenceFunction(_) => inputs
            .iter()
            .map(|input| spec.expected_output(input))
            .collect(),
    };
    let cases = inputs
        .iter()
        .zip(expected)
        .filter_map(|(input, expected)| Some((input.clone(), expected?)))
        .collect();
    run_cases(circuit, cases)
}

fn verify_truth_table(
    circuit: &Circuit,
    table: &TruthTable,
) -> Result<VerificationReport, VerifyError> {
    check_arity(circuit, table.input_arity(), table.output_arity())?;
    require_declared_rows(table)?;
    let cases = table
        .rows()
        .map(|(input, expected)| (input.clone(), expected.clone()))
        .collect();
    run_cases(circuit, cases)
}

/// A table that does not declare itself partial must have every row.
fn require_declared_rows(table: &TruthTable) -> Result<(), VerifyError> {
    if table.coverage() == Coverage::Complete && !table.is_complete() {
        return Err(VerifyError::IncompleteTruthTable {
            rows: table.len(),
            inputs: table.input_arity(),
        });
    }
    Ok(())
}

fn vectors(inputs: &[Vec<bool>]) -> Vec<InputVector> {
    inputs
        .iter()
        .map(|input| InputVector::new(input.iter().map(|&bit| Bit(bit)).collect()))
        .collect()
}

/// Simulates every `(input, expected output)` pair and reports the mismatches.
fn run_cases(
    circuit: &Circuit,
    cases: Vec<(Vec<bool>, Vec<bool>)>,
) -> Result<VerificationReport, VerifyError> {
    let inputs: Vec<Vec<bool>> = cases.iter().map(|(input, _)| input.clone()).collect();
    let outputs = simulate_batch(circuit, &vectors(&inputs)).map_err(VerifyError::Simulation)?;
    let distinct = inputs.iter().collect::<BTreeSet<_>>().len() as u128;
    let coverage = if Some(distinct) == 1u128.checked_shl(circuit.input_count() as u32) {
        Coverage::Complete
    } else {
        Coverage::Partial
    };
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
    Ok(finish(cases_evaluated, failing_cases, coverage))
}

/// Walks every input combination. Given a block's input words, its number of
/// meaningful lanes and what the circuit produced, `expected_lanes` returns the
/// wanted output of each lane, or `None` if the whole block is right.
fn verify_exhaustively(
    circuit: &Circuit,
    expected_lanes: impl Fn(&[u64], usize, &[u64]) -> Option<Vec<Vec<bool>>>,
) -> Result<VerificationReport, VerifyError> {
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
        let Some(expected) = expected_lanes(&words, lanes, &outputs) else {
            continue;
        };
        for (lane, expected) in expected.into_iter().enumerate() {
            let produced: Vec<bool> = lane_bits(&outputs, lane).collect();
            if produced != expected {
                failing_cases.push(FailingCase {
                    input: lane_bits(&words, lane).collect(),
                    expected,
                    produced,
                });
            }
        }
    }
    Ok(finish(1 << input_count, failing_cases, Coverage::Complete))
}

fn check_arity(
    circuit: &Circuit,
    input_arity: usize,
    output_arity: usize,
) -> Result<(), VerifyError> {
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

fn finish(
    cases_evaluated: usize,
    failing_cases: Vec<FailingCase>,
    coverage: Coverage,
) -> VerificationReport {
    let decision = if failing_cases.is_empty() {
        Decision::Pass
    } else {
        Decision::Fail
    };
    VerificationReport {
        coverage,
        decision,
        cases_evaluated,
        failing_cases,
    }
}

/// Seed of the sample used past the exhaustive limit: the comparison is
/// reproducible.
const SAMPLE_SEED: u64 = 0x1234_5678_9ABC_DEF0;

/// Verifies as thoroughly as the circuit allows: every input up to the
/// exhaustive limit, else the edge cases and a fixed random sample. Says which.
///
/// # Errors
///
/// Those of [`verify`] and [`verify_inputs`].
pub fn check(
    circuit: &Circuit,
    spec: &Specification,
) -> Result<(VerificationReport, Guarantee), VerifyError> {
    let inputs = circuit.input_count();
    if inputs <= MAX_EXHAUSTIVE_INPUT_BITS {
        return Ok((verify(circuit, spec)?, Guarantee::Exhaustive));
    }
    // Minimum random vectors by width (docs/07 §Umbrales).
    let sample = match inputs {
        ..=24 => 10_000,
        25..=32 => 20_000,
        _ => 50_000,
    };
    let mut vectors = edge_cases(inputs);
    vectors.extend(random(inputs, sample, SAMPLE_SEED));
    let guarantee = Guarantee::Sampled {
        vectors: vectors.len(),
    };
    Ok((verify_inputs(circuit, spec, &vectors)?, guarantee))
}

/// Whether `candidate` behaves like `reference`, which must have the same
/// number of ports: every combination is tried up to
/// [`MAX_EXHAUSTIVE_INPUT_BITS`] inputs; beyond it, the edge cases and the
/// random sample of `docs/07` (decision D-1).
///
/// Returns what was covered and, if they differ, an input that shows it.
pub fn compare_behaviour(
    reference: &Circuit,
    candidate: &Circuit,
) -> Result<(Guarantee, Option<Vec<bool>>), VerifyError> {
    let specification = Specification::ReferenceCircuit(Box::new(reference.clone()));
    let (report, guarantee) = check(candidate, &specification)?;
    let counterexample = report
        .failing_cases
        .into_iter()
        .next()
        .map(|case| case.input);
    Ok((guarantee, counterexample))
}

/// Proof that a circuit passed a full verification. [`certify`] is the only way
/// to obtain one, so whatever asks for a `Verified` cannot be handed a circuit
/// nobody checked.
///
/// ```compile_fail
/// use aonix_core::format::aoncir::CircuitDocument;
/// use aonix_verify::{VerificationReport, Verified};
///
/// fn forge(document: CircuitDocument, report: VerificationReport) -> Verified {
///     Verified { document, report }
/// }
/// ```
#[derive(Debug, Clone)]
pub struct Verified {
    document: CircuitDocument,
    report: VerificationReport,
}

impl Verified {
    pub fn document(&self) -> &CircuitDocument {
        &self.document
    }

    pub fn circuit(&self) -> &Circuit {
        &self.document.circuit
    }

    pub fn report(&self) -> &VerificationReport {
        &self.report
    }
}

/// Verifies `document`'s circuit against `spec` and, only if every input was
/// checked and passed, returns the proof.
///
/// # Errors
///
/// [`VerifyError::Failed`] if a case fails, [`VerifyError::PartialCoverage`] if
/// the specification leaves inputs unchecked, and whatever [`verify`] returns.
pub fn certify(document: CircuitDocument, spec: &Specification) -> Result<Verified, VerifyError> {
    let report = verify(&document.circuit, spec)?;
    if !report.passed() {
        return Err(VerifyError::Failed(report));
    }
    if report.coverage != Coverage::Complete {
        return Err(VerifyError::PartialCoverage);
    }
    Ok(Verified { document, report })
}
