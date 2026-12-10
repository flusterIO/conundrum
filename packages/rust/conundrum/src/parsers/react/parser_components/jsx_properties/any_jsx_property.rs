use winnow::combinator::{alt, delimited, opt, repeat};
use winnow::Parser;

use crate::lang::elements::parsed_elements::ParsedElement;
use crate::lang::runtime::state::conundrum_error_variant::ConundrumModalResult;
use crate::parsers::conundrum::logic::bool::boolean::ConundrumBoolean;
use crate::parsers::conundrum::logic::object::object::ConundrumObject;
use crate::parsers::conundrum::logic::token::ConundrumLogicToken;
use crate::parsers::javascript::object::javascript_key_value_pair::JavascriptObjectKeyValuePair;
use crate::parsers::parser_components::white_space_delimited::white_space_delimited;
use crate::parsers::parsers_shared::space_or_new_line::space_or_newline0;
use crate::parsers::react::parser_components::jsx_properties::jsx_curly_bracket_wrapped_property::any_curly_bracket_jsx_property;
use crate::parsers::react::parser_components::jsx_properties::jsx_property_key::jsx_property_key;
use crate::parsers::react::parser_components::jsx_properties::string_property::JsxStringPropertyResult;
use crate::{
    lang::runtime::traits::conundrum_input::ConundrumInput,
    parsers::react::parser_components::jsx_properties::jsx_property::JsxPropertyParser,
};

pub fn any_jsx_property(input: &mut ConundrumInput) -> ConundrumModalResult<JavascriptObjectKeyValuePair> {
    alt((JsxStringPropertyResult::parse_jsx_property,
         any_curly_bracket_jsx_property,
         jsx_property_key.map(|key| {
                             JavascriptObjectKeyValuePair { key,
             value: Box::new(ParsedElement::Logic(
                     ConundrumLogicToken::Bool(
                         ConundrumBoolean(true)
                     )
             )) }
                         }))).parse_next(input)
}

pub fn jsx_properties_string(input: &mut ConundrumInput) -> ConundrumModalResult<Option<ConundrumObject>> {
    let props_kv_pairs: Option<Vec<JavascriptObjectKeyValuePair>> = opt(delimited(space_or_newline0,
                                       repeat(0.., white_space_delimited(any_jsx_property)),
                                       space_or_newline0)).parse_next(input)?;
    match props_kv_pairs {
        Some(s) => Ok(Some(ConundrumObject::from_kv_pair_vec(s))),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use winnow::Parser;

    use crate::{
        lang::elements::parsed_elements::ParsedElement,
        parsers::{
            conundrum::logic::{object::object::ConundrumObject, token::ConundrumLogicToken},
            react::parser_components::jsx_properties::jsx_curly_bracket_wrapped_property::any_curly_bracket_jsx_property,
        },
        testing::wrap_test_content::wrap_test_conundrum_content,
    };

    /// Parses one `{…}` property in a note whose only `<Logic>` block is `logic`, checking it
    /// consumed exactly `content`.
    fn token_in(logic: &str, content: &str) -> ConundrumLogicToken {
        let mut data = wrap_test_conundrum_content(content);
        if !logic.is_empty() {
            data.state.read_arc().logic.register_source(logic);
        }
        let res = any_curly_bracket_jsx_property.parse_next(&mut data)
                                                .unwrap_or_else(|e| panic!("{:?} should parse: {:?}", content, e));
        assert_eq!(data.input, "", "{:?} should be consumed whole", content);
        match *res.value {
            ParsedElement::Logic(token) => token,
            other => panic!("{:?} is not a logic token: {:?}", content, other),
        }
    }

    fn token_of(content: &str) -> ConundrumLogicToken {
        token_in("", content)
    }

    fn number(token: &ConundrumLogicToken) -> f64 {
        match token {
            ConundrumLogicToken::Number(n) => n.as_float(),
            other => panic!("not a number: {:?}", other),
        }
    }

    fn string(token: &ConundrumLogicToken) -> String {
        match token {
            ConundrumLogicToken::String(s) => s.0.clone(),
            other => panic!("not a string: {:?}", other),
        }
    }

    fn boolean(token: &ConundrumLogicToken) -> bool {
        match token {
            ConundrumLogicToken::Bool(b) => b.0,
            other => panic!("not a boolean: {:?}", other),
        }
    }

    fn numbers(token: &ConundrumLogicToken) -> Vec<f64> {
        match token {
            ConundrumLogicToken::Array(a) => a.as_numbers().unwrap_or_else(|| panic!("not all numbers: {:?}", a)),
            other => panic!("not an array: {:?}", other),
        }
    }

    fn object(token: ConundrumLogicToken) -> ConundrumObject {
        match token {
            ConundrumLogicToken::Object(o) => o,
            other => panic!("not an object: {:?}", other),
        }
    }

    /// The error of a property that couldn't be evaluated.
    fn error(token: &ConundrumLogicToken) -> String {
        match token {
            ConundrumLogicToken::Expression(e) => e.error.clone().unwrap_or_else(|| panic!("no error on {:?}", e)),
            other => panic!("should have failed, got {:?}", other),
        }
    }

    const LOGIC: &str = "let x = [1.0, 2.0];\nlet a = true;\nlet name = \"speed\";\nfn f_gamma(v) { v * 2.0 }";

    #[test]
    fn parses_object_property() {
        let test_content = r#"myObject={#{
        myKey: "my value with a }",
        myOtherKey: 3.14,
        myThirdKey: false,
        nested: #{ list: [1, 2] }
        }}"#;
        let o = object(token_of(test_content));
        let get = |key: &str| match o.data.get(key).unwrap_or_else(|| panic!("has {}", key)).value() {
            ParsedElement::Logic(t) => t.clone(),
            other => panic!("{} is not a logic token: {:?}", key, other),
        };
        assert_eq!(string(&get("myKey")), "my value with a }");
        assert_eq!(number(&get("myOtherKey")), 3.14);
        assert!(!boolean(&get("myThirdKey")));
        let nested = object(get("nested"));
        assert!(nested.data.contains_key("list"));
    }

    #[test]
    fn javascript_objects_are_not_rhai() {
        let token = token_of("o={{a: 1}}");
        assert!(!error(&token).is_empty());
    }

    #[test]
    fn literals_are_rhai_values() {
        assert_eq!(number(&token_of("n={3}")), 3.0);
        assert_eq!(number(&token_of("n={ 3 }")), 3.0);
        assert_eq!(number(&token_of("n={-2}")), -2.0);
        assert_eq!(number(&token_of("n={2.5}")), 2.5);
        assert_eq!(number(&token_of("n={1_000}")), 1000.0);
        assert_eq!(string(&token_of(r#"s={"hi"}"#)), "hi");
        assert_eq!(string(&token_of(r#"s={"has } brace"}"#)), "has } brace");
        assert_eq!(string(&token_of(r#"s={"a \"quote\""}"#)), "a \"quote\"");
        assert_eq!(string(&token_of("s={`description's content`}")), "description's content");
        assert_eq!(string(&token_of("s={'single quoted'}")), "single quoted");
        assert_eq!(string(&token_of("s={'c'}")), "c");
        assert!(boolean(&token_of("b={true}")));
        assert!(!boolean(&token_of("b={false}")));
        assert_eq!(numbers(&token_of("a={[1, 2, 3]}")), vec![1.0, 2.0, 3.0]);
        assert_eq!(numbers(&token_of("a={[]}")), Vec::<f64>::new());
        match token_of(r#"a={["a", "b"]}"#) {
            ConundrumLogicToken::Array(a) => assert_eq!(a.as_strings(), Some(vec!["a".to_string(), "b".to_string()])),
            other => panic!("not an array: {:?}", other),
        }
        match token_of("a={[[1, 2], [3, 4]]}") {
            ConundrumLogicToken::Array(a) => assert_eq!(a.as_number_rows(), Some(vec![vec![1.0, 2.0], vec![3.0, 4.0]])),
            other => panic!("not an array: {:?}", other),
        }
        match token_of("a={[#{v: 1}, #{v: 2}]}") {
            ConundrumLogicToken::Array(a) => {
                assert_eq!(a.0.len(), 2);
                assert!(a.0.iter().all(|t| matches!(t, ConundrumLogicToken::Object(_))));
            }
            other => panic!("not an array: {:?}", other),
        }
    }

    #[test]
    fn expressions_are_evaluated_with_logic_variables() {
        assert_eq!(numbers(&token_in(LOGIC, "x={x}")), vec![1.0, 2.0]);
        assert_eq!(numbers(&token_in(LOGIC, "y={x.map(|v| f_gamma(v))}")), vec![2.0, 4.0]);
        assert_eq!(numbers(&token_in(LOGIC, "y={x * 3.0}")), vec![3.0, 6.0]);
        assert_eq!(number(&token_in(LOGIC, "v={x[1]}")), 2.0);
        assert_eq!(number(&token_in(LOGIC, "v={x.len()}")), 2.0);
        assert_eq!(number(&token_in(LOGIC, "v={if a { 1 } else { 2 }}")), 1.0);
        assert_eq!(string(&token_in(LOGIC, "v={name}")), "speed");
        assert_eq!(numbers(&token_in(LOGIC, "x={linspace(0.0, Const::c, 3)}")).len(), 3);
        assert_eq!(number(&token_in(LOGIC, "v={Const::c}")), 299_792_458.0);
        assert_eq!(number(&token_of("v={2 * 3}")), 6.0);
        assert_eq!(number(&token_of("v={(1 + 2) * 2}")), 6.0);
        assert_eq!(number(&token_of("v={#{a: 1}.a}")), 1.0);
        assert_eq!(string(&token_of(r#"v={"a" + "b"}"#)), "ab");
        assert!(!boolean(&token_of("v={true && false}")));
        assert_eq!(number(&token_of("v={[1, 2].len()}")), 2.0);
    }

    #[test]
    fn whitespace_and_line_breaks_are_fine() {
        assert_eq!(numbers(&token_in(LOGIC, "x={  x  }")), vec![1.0, 2.0]);
        assert_eq!(numbers(&token_in(LOGIC, "x={\n    x\n}")), vec![1.0, 2.0]);
        assert_eq!(numbers(&token_of("x={\n    linspace(0.0, 1.0,\n        3)\n}")), vec![0.0, 0.5, 1.0]);
    }

    #[test]
    fn braces_inside_strings_do_not_end_a_property() {
        assert_eq!(string(&token_of(r#"v={"}"}"#)), "}");
        assert_eq!(string(&token_of(r#"v={"{"}"#)), "{");
        assert_eq!(string(&token_of(r#"v={"a" + "}"}"#)), "a}");
        assert_eq!(string(&token_of("v={`}`}")), "}");
        assert_eq!(string(&token_of(r#"v={"\"}"}"#)), "\"}");
    }

    #[test]
    fn functions_are_kept_for_later() {
        for (content, params, body) in [("y={(x) => x * x}", vec!["x"], "x * x"),
                                         ("y={|x| x * x}", vec!["x"], "x * x"),
                                         ("z={(x, y) => { let r = x * x + y * y; exp(-r) }}", vec!["x", "y"], "{ let r = x * x + y * y; exp(-r) }"),
                                         ("z={|x, y| x + y}", vec!["x", "y"], "x + y"),
                                         ("y={(x) => {\n    linspace(0, 10, 50)\n}}", vec!["x"], "{\n    linspace(0, 10, 50)\n}")]
        {
            match token_of(content) {
                ConundrumLogicToken::Lambda(l) => {
                    assert_eq!(l.params, params, "{:?}", content);
                    assert_eq!(l.body, body, "{:?}", content);
                }
                other => panic!("{:?} should be a function, got {:?}", content, other),
            }
        }
    }

    #[test]
    fn failures_keep_their_error() {
        let missing = token_of("x={missing_variable}");
        assert!(error(&missing).contains("missing_variable"), "{}", error(&missing));
        assert!(!error(&token_of("x={1 +}")).is_empty());
        assert!(error(&token_of("x={()}")).contains("isn't a number"));
        assert!(error(&token_of("x={sym(\"v\")}")).contains("isn't a number"));
        assert!(!error(&token_of("x={'two words' + 1}")).is_empty());
        match token_of("x={missing_variable}") {
            ConundrumLogicToken::Expression(e) => assert_eq!(e.source, "missing_variable"),
            other => panic!("{:?}", other),
        }
    }

    #[test]
    fn a_later_logic_block_is_not_seen() {
        let mut data = wrap_test_conundrum_content("x={later}");
        let res = any_curly_bracket_jsx_property.parse_next(&mut data).expect("Parses");
        data.state.read_arc().logic.register_source("let later = 1;");
        match *res.value {
            ParsedElement::Logic(ConundrumLogicToken::Expression(e)) => assert!(e.error.is_some()),
            other => panic!("should have failed, got {:?}", other),
        }
    }

    #[test]
    fn unbalanced_properties_fail_without_consuming_input() {
        for content in ["v={}", "v={   }", "v={x]}", "v={(x}", "v={f(\"}", "v={x", "v="] {
            let mut data = wrap_test_conundrum_content(content);
            assert!(any_curly_bracket_jsx_property.parse_next(&mut data).is_err(), "{:?} should fail", content);
            assert_eq!(data.input, content, "{:?} should leave the input where it was", content);
        }
    }

    #[test]
    fn a_property_stops_at_its_own_closing_brace() {
        let mut data = wrap_test_conundrum_content("x={2} y={3} />");
        let res = any_curly_bracket_jsx_property.parse_next(&mut data).expect("Parses");
        assert_eq!(res.key, "x");
        assert_eq!(data.input, " y={3} />");
    }

    #[test]
    fn a_component_mixes_every_kind_of_property() {
        let content = "x={x} y={(x) => {\n    linspace(0, 10, 50)\n}} label=\"γ\" xMax={2 * 3} style={#{a: 1}} markers";
        let mut data = wrap_test_conundrum_content(content);
        data.state.read_arc().logic.register_source(LOGIC);
        let props = super::jsx_properties_string(&mut data).expect("Parses").expect("Has properties");
        assert_eq!(data.input.trim(), "", "Consumes every property");
        let token = |key: &str| match props.data.get(key).unwrap_or_else(|| panic!("has {}", key)).value() {
            ParsedElement::Logic(t) => t.clone(),
            other => panic!("{} is not a logic token: {:?}", key, other),
        };
        assert_eq!(numbers(&token("x")), vec![1.0, 2.0]);
        assert!(matches!(token("y"), ConundrumLogicToken::Lambda(_)));
        assert_eq!(string(&token("label")), "γ");
        assert_eq!(number(&token("xMax")), 6.0);
        assert!(matches!(token("style"), ConundrumLogicToken::Object(_)));
        assert!(boolean(&token("markers")));
    }
}
