//! AONIX viewer: the circuit on Vulkan (`docs/subsistemas/visualizacion`).
//! It shows and never changes a circuit.

mod block;
mod gpu;
mod headless;
mod png;
mod shader;
mod window;

use std::path::Path;
use std::process::ExitCode;

use aonix::agent::LearningLog;
use aonix::circuit_model::Circuit;
use aonix::format::aoncir::parse;
use aonix::view::Viewer;

const USAGE: &str = "usage: aonix-viewer <file.aoncir> [--compare <other.aoncir>] [--input <bits>]
       [--screenshot <file.png>] [--bench <frames>] [--size <width>x<height>] [--frames <n>]
       aonix-viewer <attempt.aonclg> [--step <n>] [the same options]

In the window: wheel zooms, drag pans, F fits, space animates, 1-9 flip inputs,
click selects (an output shows its cone), right click on an input traces from
it, left and right arrows replay an attempt, Esc leaves.";

#[derive(Debug, Default, PartialEq)]
struct Options {
    file: String,
    compare: Option<String>,
    /// Lines of a record already replayed.
    step: Option<u32>,
    input: Option<Vec<bool>>,
    screenshot: Option<String>,
    bench: Option<u32>,
    frames: Option<u32>,
    size: (u32, u32),
}

fn options(arguments: &[String]) -> Result<Options, String> {
    let (file, mut rest) = arguments.split_first().ok_or(USAGE)?;
    if file.starts_with('-') {
        return Err(USAGE.to_string());
    }
    let mut chosen = Options {
        file: file.clone(),
        size: (1600, 900),
        ..Options::default()
    };
    let count = |text: &str| {
        text.parse::<u32>()
            .ok()
            .filter(|&count| count > 0)
            .ok_or_else(|| format!("not a positive number: {text}"))
    };
    while let [flag, value, remaining @ ..] = rest {
        match flag.as_str() {
            "--compare" => chosen.compare = Some(value.clone()),
            "--step" => chosen.step = Some(count(value)?),
            "--screenshot" => chosen.screenshot = Some(value.clone()),
            "--bench" => chosen.bench = Some(count(value)?),
            "--frames" => chosen.frames = Some(count(value)?),
            "--input" => {
                let bits = value.chars().map(|bit| match bit {
                    '0' => Ok(false),
                    '1' => Ok(true),
                    other => Err(format!("invalid bit {other:?}")),
                });
                chosen.input = Some(bits.collect::<Result<_, _>>()?);
            }
            "--size" => {
                let (width, height) = value.split_once('x').ok_or(USAGE)?;
                chosen.size = (count(width)?, count(height)?);
                // The largest texture every Vulkan device draws.
                if chosen.size.0 > 8192 || chosen.size.1 > 8192 {
                    return Err("the size is at most 8192x8192".to_string());
                }
            }
            _ => return Err(USAGE.to_string()),
        }
        rest = remaining;
    }
    if !rest.is_empty() {
        return Err(USAGE.to_string());
    }
    Ok(chosen)
}

fn load(file: &str) -> Result<Circuit, String> {
    parse(&read(file)?).map_err(|error| format!("invalid .aoncir: {error}"))
}

fn read(file: &str) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|error| format!("cannot read {file}: {error}"))
}

/// The recorded attempt in `file`, ready to be stepped through.
fn replay(file: &str) -> Result<Viewer, String> {
    let log = LearningLog::from_toml(&read(file)?)
        .map_err(|error| format!("invalid .aonclg: {error}"))?;
    if log.circuit.is_empty() {
        return Err("this attempt never completed a circuit: nothing to draw".to_string());
    }
    let circuit = parse(&log.circuit).map_err(|error| format!("invalid .aoncir: {error}"))?;
    let steps = log
        .steps
        .into_iter()
        .map(|step| (step.action, step.accepted));
    Ok(Viewer::replaying(circuit, steps.collect()))
}

fn run(arguments: &[String]) -> Result<(), String> {
    let chosen = options(arguments)?;
    let recorded = chosen.file.ends_with(".aonclg");
    let mut viewer = match &chosen.compare {
        Some(_) if recorded => return Err("a record is not compared".to_string()),
        Some(other) => Viewer::comparing(load(&chosen.file)?, load(other)?),
        None if recorded => replay(&chosen.file)?,
        None => Viewer::new(load(&chosen.file)?),
    };
    for _ in 0..chosen.step.unwrap_or(0) {
        viewer.step(true);
    }
    if let Some(input) = &chosen.input
        && !viewer.set_inputs(input)
    {
        return Err(format!("expected {} input bit(s)", viewer.inputs().len()));
    }
    let (width, height) = chosen.size;
    if let Some(file) = &chosen.screenshot {
        headless::screenshot(&mut viewer, width, height, file)?;
        println!("written: {file}");
        return Ok(());
    }
    if let Some(frames) = chosen.bench {
        println!("{}", headless::bench(&mut viewer, width, height, frames)?);
        return Ok(());
    }
    let title = Path::new(&chosen.file)
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    window::run(viewer, &title, chosen.frames)
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Options, String> {
        let arguments: Vec<String> = line.split_whitespace().map(String::from).collect();
        options(&arguments)
    }

    #[test]
    fn options_are_read_and_mistakes_refused() {
        let chosen = read("a.aoncir --input 101 --size 640x480 --bench 5").unwrap();
        assert_eq!(chosen.input, Some(vec![true, false, true]));
        assert_eq!((chosen.size, chosen.bench), ((640, 480), Some(5)));
        for wrong in [
            "",
            "--bench 5",
            "a.aoncir --bench",
            "a.aoncir --bench 0",
            "a.aoncir --input 12",
            "a.aoncir --size 9000x10",
            "a.aoncir --nothing 1",
        ] {
            assert!(read(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn the_demo_circuit_loads() {
        let adder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/demo/four_bit_full_adder.aoncir"
        );
        assert_eq!(load(adder).unwrap().input_count(), 9);
    }

    /// Needs a Vulkan device, so it is run by hand: `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs a Vulkan GPU"]
    fn a_frame_is_drawn_and_saved() {
        let adder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/demo/four_bit_full_adder.aoncir"
        );
        let file = std::env::temp_dir().join(format!("aonix_viewer_{}.png", std::process::id()));
        // Not split from a line: the path of the repository may hold spaces.
        let arguments = vec![
            adder.to_string(),
            "--screenshot".to_string(),
            file.display().to_string(),
        ];
        run(&arguments).unwrap();
        assert!(std::fs::metadata(&file).unwrap().len() > 100_000);
        let _ = std::fs::remove_file(file);
    }
}
