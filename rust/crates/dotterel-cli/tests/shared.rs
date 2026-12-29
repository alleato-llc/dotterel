//! The renders every engine has to reproduce (`fixtures/cases.txt`). When one
//! is meant to change, `scripts/parity.py --write` rewrites them, and the Swift
//! engine has to follow.

use std::path::Path;
use std::process::Command;

#[test]
fn shared_renders_are_reproduced() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures");
    let cases = std::fs::read_to_string(fixtures.join("cases.txt")).unwrap();
    let mut count = 0;
    for line in cases
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let mut fields = line.split('\t');
        let (name, image) = (fields.next().unwrap(), fields.next().unwrap());
        let output = Command::new(env!("CARGO_BIN_EXE_dotterel"))
            .current_dir(&fixtures)
            .arg(format!("images/{image}"))
            .args(fields)
            .output()
            .unwrap();
        let expected = std::fs::read(fixtures.join(format!("renders/{name}.ans"))).unwrap();
        assert!(output.stdout == expected, "{name} differs");
        count += 1;
    }
    assert!(count > 0, "no cases");
}
