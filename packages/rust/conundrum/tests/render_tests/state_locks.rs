//! Rendering must never hold a lock on the parse state while it compiles children: children
//! compile on other threads, and anything they parse (a heading, a `Docs??` request) takes the
//! write lock. A held read lock then blocks both sides forever.

use std::{sync::mpsc, thread, time::Duration};

use conundrum_lang::lang::runtime::{
    run_conundrum::{ParseConundrumOptions, run_conundrum},
    state::parse_state::{ConundrumCompileTarget, ConundrumModifier},
};

/// Compiles on another thread, failing instead of hanging when the compile deadlocks.
fn compile_within_timeout(content: &str, target: ConundrumCompileTarget, modifiers: Vec<ConundrumModifier>) -> String {
    let content = content.to_string();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let result = run_conundrum(ParseConundrumOptions { content,
                                                           target,
                                                           modifiers,
                                                           trusted: true,
                                                           ..Default::default() });
        let _ = sender.send(result.map(|r| r.content).map_err(|e| format!("{:?}", e)));
    });
    receiver.recv_timeout(Duration::from_secs(20))
            .expect("The compile finished instead of deadlocking.")
            .expect("Compiles")
}

#[test]
fn a_footnote_with_docs_compiles_to_markdown() {
    let content = "# Title\n\nA claim.[^1]\n\n[^1]: Admonition??\n";
    let out = compile_within_timeout(content, ConundrumCompileTarget::Markdown, Vec::new());
    assert!(out.contains("[^1]:"), "The footnote is in the output: {out}");
}

#[test]
fn a_footnote_with_docs_compiles_for_ai_input() {
    let content = "# Title\n\nA claim.[^1]\n\n[^1]: Admonition??\n";
    compile_within_timeout(content, ConundrumCompileTarget::Markdown, vec![ConundrumModifier::ForAIInput]);
}
