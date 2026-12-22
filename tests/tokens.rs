// The new components take their colours from the theme and their sizes from the tokens.
use std::fs;

#[test]
fn no_new_component_types_a_colour_or_a_size() {
    let files = ["button", "choice", "field", "mark", "nav", "overlay", "toast", "tone"];
    for file in files {
        let text = fs::read_to_string(format!("{}/src/{file}.rs", env!("CARGO_MANIFEST_DIR"))).unwrap();
        // An app may type a size, and so may the examples in the documentation.
        let code = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim_start().starts_with("///"));
        for (i, line) in code {
            for typed in ["px(", "rems(", "rgb(", "rgba(", "hsla("] {
                let found = line.match_indices(typed).any(|(at, _)| {
                    // `.px(` is a padding, and what is in it is looked at by the other names.
                    let own = line[..at].ends_with(|c: char| c == '.' || c.is_alphanumeric() || c == '_');
                    let digit = line[at + typed.len()..].starts_with(|c: char| c.is_ascii_digit());
                    !own || digit
                });
                assert!(!found, "src/{file}.rs:{}: {}", i + 1, line.trim());
            }
        }
    }
}

#[test]
fn every_row_of_the_coverage_says_what_is_there() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/coverage.md")).unwrap();
    let rows: Vec<_> = text
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Component") && !l.starts_with("| ---"))
        .collect();
    assert!(rows.len() > 60);
    for row in rows {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        let (status, here) = (cells[3], cells[4]);
        let fine = match status {
            "have" | "added" => !here.is_empty(),
            _ => status.starts_with("left out, because "),
        };
        assert!(fine, "{row}");
    }
}
