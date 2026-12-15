use assert_cmd::Command;
use predicates::prelude::*;

macro_rules! cmd_success_tests {
    ($($name:ident: $value:expr,)*) => {
    $(
        #[test]
        fn $name(){
            let (stdin, args, expected) = $value;
            Command::cargo_bin("htmlq")
                .unwrap()
                .args(args)
                .write_stdin(stdin)
                .assert()
                .success()
                .stdout(predicate::str::diff(expected));
        }
    )*
    }
}

cmd_success_tests!(
    find_by_class: (
        "<html><head></head><body><div class=\"hi\"><a href=\"/foo/bar\">Hello</a></div></body></html>",
        [".hi"],
        "<div class=\"hi\"><a href=\"/foo/bar\">Hello</a></div>\n"
    ),
    find_by_id: (
        "<html><head></head><body><div id=\"my-id\"><a href=\"/foo/bar\">Hello</a></div></body></html>",
        ["#my-id"],
        "<div id=\"my-id\"><a href=\"/foo/bar\">Hello</a></div>\n"
    ),
    remove_every_matching_descendant: (
        r#"<div id="my-id"><a href="/one">first</a><span class="drop"><a href="/two">nested</a></span><strong>keep</strong><a href="/three">last</a><span class="drop">also remove</span></div>"#,
        ["#my-id", "--remove-nodes", "a", "--remove-nodes", ".drop"],
        "<div id=\"my-id\"><strong>keep</strong></div>\n"
    ),
    remove_nodes_before_extracting_text: (
        r#"<main><p>one<span class="drop">hidden</span><em> two</em><span class="drop">also hidden</span></p><p>three<span class="drop">hidden</span> four</p></main>"#,
        ["p", "--text", "--remove-nodes", ".drop"],
        "one two\nthree four\n"
    ),
    remove_first_child_without_losing_later_selections: (
        r#"<main><p><span class="drop">hidden</span>one</p><p>two</p></main>"#,
        ["p", "--text", "--remove-nodes", ".drop"],
        "one\ntwo\n"
    ),
    omit_removed_nodes_that_also_match_the_output_selector: (
        r#"<main><p class="drop">hidden</p><p>keep</p></main>"#,
        ["main, p", "--remove-nodes", ".drop"],
        "<main><p>keep</p></main>\n<p>keep</p>\n"
    ),
    remove_links: (
        "<html><head></head><body><div id=\"my-id\"><a href=\"/foo/bar\">Hello</a></div></body></html>",
        ["#my-id", "--remove-nodes", "a"],
        "<div id=\"my-id\"></div>\n",
    ),
);
