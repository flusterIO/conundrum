use rhai::Dynamic;

use super::*;

const DATA: &str = "let t = table::from_csv(\"site,v,w\\nA,3,1.5\\nB,,2\\nA,1,NA\\nC,10,4\");
    let sites = table::from_rows([#{ site: \"A\", name: \"North\" }, #{ site: \"C\", name: \"South\" }]);";

fn run(code: &str) -> Result<Dynamic, String> {
    let mut engine = crate::parsers::conundrum::rhai::logic_runtime::build_engine(None);
    engine.register_static_module("table", module());
    engine.eval::<Dynamic>(&format!("{DATA}\n{code}")).map_err(|e| e.to_string())
}

#[track_caller]
fn csv(code: &str, expected: &str) {
    let table = run(code).unwrap_or_else(|e| panic!("{code}: {e}")).cast::<Table>();
    assert_eq!(table.to_csv(usize::MAX), expected, "{code}");
}

#[track_caller]
fn shows(code: &str, expected: &str) {
    assert_eq!(run(code).unwrap_or_else(|e| panic!("{code}: {e}")).to_string(), expected, "{code}");
}

#[track_caller]
fn refuses(code: &str, words: &str) {
    let problem = run(code).map(|v| panic!("{code} gave {v:?}")).unwrap_err();
    assert!(problem.contains(words), "{code}: {problem}");
}

#[test]
fn reads_each_kind_of_column() {
    let kinds = |text: &str| {
        let table = run(&format!("table::from_csv({text:?})")).unwrap().cast::<Table>();
        table.series().iter().map(|c| c.dtype().to_string()).collect::<Vec<_>>().join(" ")
    };
    assert_eq!(kinds("a,b,c,d\n1,1.5,true,x\n2,2,false,y"), "i64 f64 bool str");
    assert_eq!(kinds("a,b,c\n007,1e3,inf\n12,NA,2"), "str f64 str");
    assert_eq!(kinds("a,b\n1,\nx,NA"), "str str");
    csv("t", "site,v,w\nA,3,1.5\nB,,2.0\nA,1,\nC,10,4.0");
    csv("table::from_columns(#{ b: [1, 2], a: [\"x, y\", ()] })", "a,b\n\"x, y\",1\n,2");
    csv("table::from_rows([#{ a: 1 }, #{ b: 2.5 }])", "a,b\n1,\n,2.5");
}

#[test]
fn columns_can_be_added_and_changed() {
    csv("t[\"x\"] = t[\"v\"] * 2 + 1; t.select([\"x\"])", "x\n7\n\n3\n21");
    csv("t[\"x\"] = 1 / t[\"v\"]; t.select([\"x\"]).tail(1)", "x\n0.1");
    csv("t[\"x\"] = 5; t.select([\"x\"]).head(2)", "x\n5\n5");
    csv("t.with_column(\"x\", [1, 2, 3, 4]).drop([\"site\", \"w\"]).head(1)", "v,x\n3,1");
    csv("let u = t.with_column(\"x\", 1); t.head(1)", "site,v,w\nA,3,1.5");
    csv("let u = t; u[\"v\"] = 0; t.head(1)", "site,v,w\nA,3,1.5");
    csv("t.rename(\"v\", \"speed\").select([\"speed\"]).head(1)", "speed\n3");
    shows("(t[\"v\"] ** 2).to_array()[3]", "100.0");
    shows("t[\"v\"].map(|x| if x == () { 0 } else { x + 1 }).sum()", "17");
    shows("round(sin(t[\"w\"]), 3)[0]", "0.997");
}

#[test]
fn rows_can_be_chosen_and_combined() {
    csv("t.filter(t[\"v\"] > 2).select([\"v\"])", "v\n3\n10");
    csv("t.filter((t[\"site\"] == \"A\") & !(t[\"v\"] >= 3)).select([\"v\"])", "v\n1");
    csv("t.filter(|r| r.site != \"A\").select([\"site\"])", "site\nB\nC");
    csv("t.sort(\"v\", true).select([\"v\"])", "v\n10\n3\n1\n");
    csv("t.sort([\"site\", \"v\"]).select([\"site\", \"v\"])", "site,v\nA,1\nA,3\nB,\nC,10");
    csv("t.drop_missing().select([\"site\"])", "site\nA\nC");
    csv("t.fill_missing(0).select([\"v\", \"w\"])", "v,w\n3,1.5\n0,2.0\n1,0.0\n10,4.0");
    csv("t.join(sites, \"site\").select([\"v\", \"name\"])", "v,name\n3,North\n1,North\n10,South");
    csv("t.join(sites, \"site\", \"left\").select([\"site\", \"name\"])", "site,name\nA,North\nB,\nA,North\nC,South");
    csv("t.head(1).append(t.tail(1)).select([\"site\"])", "site\nA\nC");
    csv("t.select([\"site\"]).unique()", "site\nA\nB\nC");
    csv("t.group_by(\"site\", #{ v: \"sum\", w: \"count\" })", "site,v,w\nA,4,1\nB,0,1\nC,10,1");
    csv("t.select([\"site\", \"v\"]).tail(2).transpose(\"site\")", "column,A,C\nv,1,10");
    shows("t.describe()[\"v\"][1]", "1.0");
    shows("t.row(-1).site", "C");
}

#[test]
fn works_with_sql() {
    csv("t.sql(\"SELECT site, SUM(v) AS total FROM self GROUP BY site HAVING SUM(v) > 1 ORDER BY total DESC\")", "site,total\nC,10\nA,4");
    refuses("t.sql(\"SELECT * FROM read_csv('/etc/hosts')\")", "isn't allowed");
}

#[test]
fn whole_numbers_never_wrap() {
    let large = "let c = table::from_columns(#{ n: [9223372036854775807, 1] })[\"n\"];";
    shows(&format!("{large} (c + 1)[1]"), "2.0");
    shows(&format!("{large} c.sum() > 9.2e18"), "true");
}

#[test]
fn empty_tables_never_crash() {
    for make in ["t.head(0)", "table::from_csv(\"a,v,w,site\")", "t.filter(t[\"v\"] > 99)"] {
        for work in ["e.describe()", "e.sort(\"v\")", "e.unique()", "e.drop_missing()", "e.fill_missing(1)", "e.transpose()", "e.to_rows()",
                     "e.append(e)", "e.join(e, \"site\")", "e.group_by(\"site\", #{ v: \"count\" })", "e[\"v\"].max()", "e[\"v\"].mean()",
                     "e[\"v\"].sum()", "e[\"x\"] = 1", "e.sql(\"SELECT * FROM self\")", "e.to_csv()", "e[\"v\"] + e[\"w\"]"]
        {
            run(&format!("let e = {make}; {work}")).unwrap_or_else(|e| panic!("{make} {work}: {e}"));
        }
        refuses(&format!("let e = {make}; e.row(0)"), "There's no row 0");
    }
    run("let e = table::from_columns(#{}); e.describe(); e.to_csv(); e.rows").unwrap();
}

#[test]
fn says_what_is_wrong() {
    refuses("t[\"speed\"]", "There's no column `speed`. The columns are `site`, `v`, `w`.");
    refuses("t[\"x\"] = [1, 2]", "has 2 values, but the table has 4 rows");
    refuses("t[\"site\"] + 1", "isn't a column of numbers");
    refuses("t[\"site\"] > 1", "can't be compared");
    refuses("t[\"v\"] + t.head(2)[\"v\"]", "different lengths");
    refuses("t.rename(\"v\", \"w\")", "already");
    refuses("t.join(sites, \"site\", \"sideways\")", "isn't a kind of join");
    refuses("t.append(sites)", "different columns");
    refuses("t.group_by(\"site\", #{ v: \"best\" })", "can't summarize");
    refuses("t.group_by(\"v\", #{ site: \"mean\" })", "isn't a column of numbers");
    refuses("t.transpose(\"site\")", "is repeated or blank");
    refuses("table::from_columns(#{ a: [1, \"x\"] })", "one kind");
    refuses("table::from_columns(#{ a: [1], b: [1, 2] })", "rows, but");
    refuses("t.filter(t[\"v\"])", "true/false column");
}
