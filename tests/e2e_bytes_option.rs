// Proofs of `tally --bytes` (card 1). They keep running after every later card.
mod common;
use common::*;

fn tmp(name: &str, data: &[u8]) -> String {
    let d = std::env::temp_dir().join(format!("tally_bytes_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join(name);
    std::fs::write(&p, data).unwrap();
    p.to_string_lossy().into_owned()
}

#[test]
fn bytes_single_file() {
    let a = tmp("a.txt", b"a b\nc\n");
    let o = run(&["--bytes", &a], None);
    assert!(o.status.success());
    assert_eq!(stdout(&o), "6\n");
    assert!(stderr(&o).is_empty());
}

#[test]
fn bytes_many_inputs_in_order() {
    let a = tmp("a2.txt", b"a b\nc\n");
    let b = tmp("b2.txt", b"x\n\n\n");
    let e = tmp("e2.txt", b"");
    let o = run(&["--bytes", &b, &a, &e], None);
    assert!(o.status.success());
    assert_eq!(stdout(&o), "4\n6\n0\n");
}

#[test]
fn bytes_counts_bytes_not_chars() {
    let u = tmp("u.txt", "é\n".as_bytes());
    assert_eq!(stdout(&run(&["--bytes", &u], None)), "3\n");
}

#[test]
fn bytes_stdin() {
    let o = run(&["--bytes"], Some("one two\nthree\n"));
    assert!(o.status.success());
    assert_eq!(stdout(&o), "14\n");
}

#[test]
fn bytes_json_only_bytes_field_either_order() {
    let a = tmp("a3.txt", b"a b\nc\n");
    let b = tmp("b3.txt", b"x\n\n\n");
    for args in [["--bytes", "--json", &b, &a], ["--json", "--bytes", &b, &a]] {
        let o = run(&args, None);
        assert!(o.status.success());
        assert_eq!(stdout(&o), "{\"bytes\":4}\n{\"bytes\":6}\n");
    }
}

#[test]
fn help_mentions_bytes() {
    let o = run(&["--help"], None);
    assert!(o.status.success());
    assert!(stdout(&o).contains("--bytes"));
}

#[test]
fn bytes_missing_file_still_exits_2() {
    let a = tmp("a4.txt", b"a\n");
    let o = run(&["--bytes", &a, "/no/such/file"], None);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("/no/such/file"));
}

#[test]
fn lines_option_unchanged() {
    let a = tmp("a5.txt", b"a b\nc\n");
    let b = tmp("b5.txt", b"x\n\n\n");
    assert_eq!(stdout(&run(&["--lines", &b, &a], None)), "3\n2\n");
    assert_eq!(
        stdout(&run(&["--lines", "--json", &a], None)),
        "{\"lines\":2}\n"
    );
}
