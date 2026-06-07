use std::fs;
use std::path::PathBuf;

/// Runs every `samples/*.txt` through `run()` and compares the produced output
/// against the matching `samples/*.out` from the official 1brc repo.
///
/// Discovery is dynamic: dropping a new `<name>.txt` / `<name>.out` pair into
/// `samples/` is enough — no need to touch this test.
#[test]
fn matches_official_samples() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let samples = PathBuf::from(manifest).join("samples");

    let mut pairs: Vec<PathBuf> = fs::read_dir(&samples)
        .expect("samples/ directory should exist")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "txt"))
        .collect();
    pairs.sort();

    assert!(!pairs.is_empty(), "no *.txt samples found in {samples:?}");

    let mut failures = Vec::new();

    for input in &pairs {
        let name = input.file_stem().unwrap().to_string_lossy().into_owned();
        let expected_path = input.with_extension("out");
        let Ok(expected) = fs::read_to_string(&expected_path) else {
            failures.push(format!("{name}: missing expected output {expected_path:?}"));
            continue;
        };

        let out_path = std::env::temp_dir().join(format!("brc-test-{name}.out"));
        brc::run(&input.to_string_lossy(), &out_path.to_string_lossy());

        let got = fs::read_to_string(&out_path).expect("output file should be written");

        if got.trim_end() != expected.trim_end() {
            failures.push(format!(
                "{name}:\n  expected: {}\n  got:      {}",
                expected.trim_end(),
                got.trim_end()
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "{} of {} samples failed:\n\n{}",
        failures.len(),
        pairs.len(),
        failures.join("\n\n")
    );
}
