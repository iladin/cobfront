//! USAGE words that are other names for ones the AST already has.

use cobfront::ast::*;
use cobfront::{parse_source, MemLoader, Options};

fn usage_of(data: &str) -> Option<Usage> {
    let src = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       {}\n       PROCEDURE DIVISION.\n           STOP RUN.\n",
        data
    );
    let p = parse_source(&src, "t.cbl", &mut MemLoader::default(), &Options::default());
    assert!(!p.has_errors(), "{:?}", p.render_diagnostics());
    p.unit.programs[0].data.working_storage[0].usage.clone()
}

#[test]
fn binary_long_long_is_binary_double() {
    for (data, signed) in [
        ("01 X BINARY-LONG-LONG.", true),
        ("01 X BINARY-LONG-LONG SIGNED.", true),
        ("01 X USAGE BINARY-LONG-LONG UNSIGNED.", false),
    ] {
        assert_eq!(
            usage_of(data),
            Some(Usage::FixedBinary {
                word: "BINARY-DOUBLE".into(),
                signed
            }),
            "{}",
            data
        );
    }
}
