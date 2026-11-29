//! The golden run: the three commands on the worked example print exactly `examples/heat_pump.out`.

use std::path::Path;
use std::process::Command;

/// The example's numbers are the design note's: a change to any rule that moves them shows here first.
#[test]
fn the_heat_pump_example_prints_its_golden_output() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut printed = String::new();
    for command in ["show", "tests", "score"] {
        let out = Command::new(env!("CARGO_BIN_EXE_dialectic"))
            .args([command, "examples/heat_pump.toml"])
            .current_dir(&root)
            .output()
            .expect("the binary runs");
        assert!(out.status.success(), "{command}: {}", String::from_utf8_lossy(&out.stderr));
        printed +=
            &format!("$ dialectic {command} examples/heat_pump.toml\n{}\n", String::from_utf8_lossy(&out.stdout));
    }
    let golden = std::fs::read_to_string(root.join("examples/heat_pump.out")).expect("the golden file");
    assert!(
        printed == golden,
        "the output differs from examples/heat_pump.out; if the change is meant, write the new output there:\n{printed}"
    );
}
