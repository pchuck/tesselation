use super::{explore, parse_explore};

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn explore_parse_requires_tiling() {
    let err = parse_explore(&args(&["--top-k", "3"])).unwrap_err();
    assert!(err.contains("--tiling is required"));
}

#[test]
fn explore_parse_rejects_bad_top_k() {
    let err = parse_explore(&args(&["--tiling", "square", "--top-k", "0"])).unwrap_err();
    assert!(err.contains("--top-k"));
    let err = parse_explore(&args(&["--tiling", "square", "--top-k", "x"])).unwrap_err();
    assert!(err.contains("--top-k"));
}

#[test]
fn explore_parse_rejects_unknown_option() {
    let err = parse_explore(&args(&["--tiling", "square", "--bogus"])).unwrap_err();
    assert!(err.contains("unknown option --bogus"));
}

#[test]
fn explore_rejects_unknown_tiling() {
    let err = explore(&args(&["--tiling", "no-such-tiling"])).unwrap_err();
    assert!(err.contains("unknown tiling: no-such-tiling"));
}
