//! C001-T-004 spike: `brush-parser` in bash mode on every C001-IF-011 §4.1 construct.
//!
//! Each case parses a command and lists every simple command at any depth (C001-IF-011 §4.2),
//! with its words as written, its source text from the parser's byte spans (§4.4) and its
//! redirections (§4.6). C001-T-039 moved the spike walker into the adapter (`adapter.rs`); these
//! cases stay as its regression suite. Scenario IDs name the acceptance scenarios a case mirrors.

use super::adapter::subcommands;

/// The words of every simple command (since C001-T-134 the analysis also lists evaluating
/// constructs and the redirections of compound commands, which are no simple commands).
fn words_of(src: &str) -> Vec<Vec<String>> {
    use super::model::Kind;
    match subcommands(src) {
        Ok(cmds) => cmds
            .into_iter()
            .filter(|c| matches!(c.kind, Kind::Simple | Kind::Evaluating))
            .map(|c| c.words.into_iter().map(|w| w.text).collect())
            .collect(),
        Err(e) => panic!("{src:?} did not parse: {e}"),
    }
}

fn texts(words: &[super::Word]) -> Vec<&str> {
    words.iter().map(|w| w.text.as_str()).collect()
}

fn owned(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|r| r.iter().map(|s| (*s).to_owned()).collect())
        .collect()
}

// ---- §4.1 lists and pipelines (C001-TS-0736, C001-TS-0737) ----

#[test]
fn spike_lists_and_pipelines_ts_0736() {
    let expected = owned(&[&["make", "release"], &["curl", "https://example.com/"]]);
    for sep in [" && ", " || ", "; ", " | ", " |& ", " & ", "\n"] {
        let src = format!("make release{sep}curl https://example.com/");
        assert_eq!(words_of(&src), expected, "separator {sep:?}");
    }
}

#[test]
fn spike_allowed_and_read_only_ts_0737() {
    assert_eq!(
        words_of("make release && ls dist"),
        owned(&[&["make", "release"], &["ls", "dist"]])
    );
}

#[test]
fn spike_pipe_and_adds_stderr_duplication() {
    // `|&` is parsed as `|` plus `2>&1` on the left command.
    let cmds = subcommands("make |& tee log").expect("parses");
    assert_eq!(texts(&cmds[0].words), ["make"]);
    assert_eq!(cmds[0].redirects, [("2>&".to_owned(), "1".to_owned())]);
    assert_eq!(texts(&cmds[1].words), ["tee", "log"]);
}

// ---- §4.2 nested subcommands (C001-TS-0738) ----

#[test]
fn spike_nested_deny_targets_ts_0738() {
    let cases: [(&str, &[&[&str]]); 5] = [
        (
            "echo ok; rm -rf build",
            &[&["echo", "ok"], &["rm", "-rf", "build"]],
        ),
        (
            "(cd /work/proj && rm -rf build)",
            &[&["cd", "/work/proj"], &["rm", "-rf", "build"]],
        ),
        (
            "echo $(rm -rf build)",
            &[&["echo", "$(rm -rf build)"], &["rm", "-rf", "build"]],
        ),
        (
            "echo `rm -rf build`",
            &[&["echo", "`rm -rf build`"], &["rm", "-rf", "build"]],
        ),
        (
            "for d in build; do rm -rf $d; done",
            &[&["rm", "-rf", "$d"]],
        ),
    ];
    for (src, expected) in cases {
        assert_eq!(words_of(src), owned(expected), "{src}");
    }
}

#[test]
fn spike_group_and_subshell() {
    assert_eq!(
        words_of("{ echo a; rm b; } && (ls; pwd)"),
        owned(&[&["echo", "a"], &["rm", "b"], &["ls"], &["pwd"]])
    );
}

#[test]
fn spike_substitution_inside_double_quotes() {
    assert_eq!(
        words_of("echo \"x $(rm -rf y) z\""),
        owned(&[&["echo", "\"x $(rm -rf y) z\""], &["rm", "-rf", "y"]])
    );
    assert_eq!(
        words_of("echo \"$(echo \"$(rm deep)\")\""),
        owned(&[
            &["echo", "\"$(echo \"$(rm deep)\")\""],
            &["echo", "\"$(rm deep)\""],
            &["rm", "deep"],
        ])
    );
}

#[test]
fn spike_backquotes_inside_double_quotes() {
    assert_eq!(
        words_of("echo \"`rm q`\""),
        owned(&[&["echo", "\"`rm q`\""], &["rm", "q"]])
    );
}

#[test]
fn spike_here_documents() {
    // Unquoted delimiter: the body is expanded, so its substitution runs.
    let unquoted = words_of("cat <<EOF\nline $(rm a)\nEOF\n");
    assert_eq!(unquoted, owned(&[&["cat"], &["rm", "a"]]));
    // Quoted delimiter: the body is literal text.
    assert_eq!(
        words_of("cat <<'EOF'\nline $(rm a)\nEOF\n"),
        owned(&[&["cat"]])
    );
    assert_eq!(
        words_of("cat <<\"EOF\"\nline $(rm a)\nEOF\n"),
        owned(&[&["cat"]])
    );
    // `<<-` strips leading tabs and is still a here-document.
    assert_eq!(words_of("cat <<-EOF\n\tx\n\tEOF\n"), owned(&[&["cat"]]));
}

#[test]
fn spike_case_patterns() {
    assert_eq!(
        words_of("case $x in a) rm a;; b|c) echo b;; *) ls;; esac"),
        owned(&[&["rm", "a"], &["echo", "b"], &["ls"]])
    );
}

#[test]
fn spike_extended_test_and_arithmetic() {
    assert_eq!(
        words_of("[[ -f x && $y == z ]] && echo yes"),
        owned(&[&["echo", "yes"]])
    );
    assert_eq!(
        words_of("(( n > 1 )) || echo small"),
        owned(&[&["echo", "small"]])
    );
}

#[test]
fn spike_process_substitution() {
    let cmds = words_of("diff <(ls a) <(ls b) && tee >(rm c) < in");
    assert!(cmds.contains(&owned(&[&["ls", "a"]])[0]), "{cmds:?}");
    assert!(cmds.contains(&owned(&[&["ls", "b"]])[0]), "{cmds:?}");
    assert!(cmds.contains(&owned(&[&["rm", "c"]])[0]), "{cmds:?}");
    assert_eq!(cmds[0][0], "diff");
}

#[test]
fn spike_redirections_of_ifc_011_4_6() {
    let cases: [(&str, &str, &str); 9] = [
        ("cat < in", "<", "in"),
        ("echo x > out", ">", "out"),
        ("echo x >> out", ">>", "out"),
        ("echo x >| out", ">|", "out"),
        ("cmd &> out", "&>", "out"),
        ("cmd &>> out", "&>>", "out"),
        ("cmd 2> err", "2>", "err"),
        ("cmd 3>> log", "3>>", "log"),
        ("cmd <> both", "<>", "both"),
    ];
    for (src, op, target) in cases {
        let cmds = subcommands(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert_eq!(cmds.len(), 1, "{src}");
        assert!(
            cmds[0]
                .redirects
                .contains(&(op.to_owned(), target.to_owned())),
            "{src}: {:?}",
            cmds[0].redirects
        );
        assert!(
            !cmds[0].words.iter().any(|w| w.text == target),
            "{src}: target not a word"
        );
    }
    // A file-descriptor duplication is a redirection, not a file operand.
    let dup = subcommands("cmd 2>&1").expect("parses");
    assert_eq!(dup[0].redirects, [("2>&".to_owned(), "1".to_owned())]);
}

#[test]
fn spike_leading_assignments() {
    assert_eq!(
        words_of("LANG=C BAR=$(rm x) make arg"),
        owned(&[&["LANG=C", "BAR=$(rm x)", "make", "arg"], &["rm", "x"]])
    );
}

#[test]
fn spike_if_while_until_function() {
    assert_eq!(
        words_of("if a; then b; elif c; then d; else e; fi"),
        owned(&[&["a"], &["b"], &["c"], &["d"], &["e"]])
    );
    assert_eq!(words_of("while a; do b; done"), owned(&[&["a"], &["b"]]));
    assert_eq!(words_of("until a; do b; done"), owned(&[&["a"], &["b"]]));
    assert_eq!(words_of("f() { rm x; }; f"), owned(&[&["rm", "x"], &["f"]]));
}

// ---- §4.1 unparseable commands (C001-TS-0739, C001-REQ-0729) ----

#[test]
fn spike_unparseable_ts_0739() {
    for src in [
        "make release &&",
        "echo \"x; rm -rf ~",
        "rm -rf build &&",
        "cat <<EOF\nno end\n",
        "echo 'open",
        "(ls",
        "echo $(ls",
    ] {
        assert!(subcommands(src).is_err(), "{src:?} must not parse");
    }
}

// ---- §4.4 source positions ----

#[test]
fn spike_source_spans_give_matching_text() {
    let cmds = subcommands("FOO=1   git  'log  x'   && ls").expect("parses");
    assert_eq!(cmds[0].text, "FOO=1   git  'log  x'");
    assert_eq!(cmds[1].text, "ls");
    // Multi-byte text: spans are byte offsets.
    let utf8 = subcommands("echo é && ls").expect("parses");
    assert_eq!(utf8[0].text, "echo é");
}
