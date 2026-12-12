use super::new_cmd;
use std::io::Write;
use std::path::Path;
use std::process::{Output, Stdio};
use std::time::Instant;

fn exit_code(output: &Output) -> Result<i32, String> {
    output.status.code().ok_or_else(|| {
        format!(
            "Process terminated without an exit code ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

pub(super) fn compare_results(
    original: &str,
    target: &str,
    original_exit: i32,
    target_exit: i32,
) -> Option<String> {
    if original_exit != target_exit {
        return Some(format!(
            "Exit code mismatch: original {}, transpiled {}",
            original_exit, target_exit
        ));
    }
    if original.replace("\r\n", "\n") != target.replace("\r\n", "\n") {
        return Some(format!(
            "Stdout mismatch!\n--- Original ---\n{}\n--- Transpiled ---\n{}",
            original, target
        ));
    }
    None
}

pub(super) fn run_binary_timed(bin: &Path) -> Result<(String, i32, u128), String> {
    let t0 = Instant::now();
    let output = new_cmd(bin)
        .output()
        .map_err(|e| format!("Failed to run binary: {}", e))?;
    let first_us = t0.elapsed().as_micros();
    let code = exit_code(&output)?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();

    let run_us = if first_us < 40_000 {
        let mut samples = vec![first_us];
        for _ in 0..2 {
            let t = Instant::now();
            if let Ok(o) = new_cmd(bin).output() {
                if o.status == output.status && o.stdout == output.stdout {
                    samples.push(t.elapsed().as_micros());
                }
            }
        }
        samples.sort_unstable();
        samples[samples.len() / 2]
    } else {
        first_us
    };

    Ok((stdout, code, run_us))
}

pub(super) fn run_binary_with_stdin(
    bin: &Path,
    stdin_data: &str,
) -> Result<(String, i32, u128), String> {
    let t0 = Instant::now();
    let mut child = new_cmd(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn binary: {}", e))?;
    if let Some(mut sin) = child.stdin.take() {
        let _ = sin.write_all(stdin_data.as_bytes());
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("Failed waiting on binary: {}", e))?;
    let elapsed_us = t0.elapsed().as_micros();
    let code = exit_code(&output)?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((stdout, code, elapsed_us))
}
