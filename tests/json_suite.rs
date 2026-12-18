//! The `JSONTestSuite` object cases, each read inside a `;;;` block.
//! A `y_` case reads, and an `n_` case gives a fault on a line of the block.

#[path = "json_suite/fixture.rs"]
mod fixture;

use fixture::cases;
use front_matter::{Fault, find, read};

/// Reads a case inside a `;;;` block.
fn read_case(case: &str) -> Result<usize, Fault> {
    // TODO([#18](https://github.com/victor-software-house/front-matter/issues/18)): clear template lint baselines.
    // ast-grep-ignore: no-escaped-newline
    let source = format!(";;;\n{case}\n;;;\n");
    let block = find(&source).ok_or_else(|| Fault {
        line: 0,
        message: "the case is inside a block that find does not give".to_owned(),
    })?;
    read(&source, &block).map(|values| values.len())
}

#[test]
fn each_y_case_reads() {
    for (name, case) in cases("y_") {
        if let Err(fault) = read_case(&case) {
            panic!("{name} does not read: {fault}");
        }
    }
}

#[test]
fn each_n_case_gives_a_fault() {
    for (name, case) in cases("n_") {
        match read_case(&case) {
            Ok(count) => panic!("{name} reads with {count} values"),
            Err(fault) => assert!(
                fault.line >= 2,
                "{name} has its fault on line {}, before the case",
                fault.line
            ),
        }
    }
}
