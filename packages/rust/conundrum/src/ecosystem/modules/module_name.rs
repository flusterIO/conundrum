//! Which names a module can have. Hosts check names with the same rules as imports do.

use std::sync::LazyLock;

use rhai::Engine;

const MAX_NAME_LENGTH: usize = 64;

/// Why `name` can't be a module's name, or `None` if it can: 1 to 64 lowercase letters, digits and
/// `_`, starting with a letter, and usable as `import "…" as <name>;`.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn module_name_problem(name: String) -> Option<String> {
    name_problem(&name)
}

pub(crate) fn name_problem(name: &str) -> Option<String> {
    static ENGINE: LazyLock<Engine> = LazyLock::new(Engine::new_raw);

    let Some(first) = name.chars().next() else {
        return Some("A module needs a name.".to_string());
    };
    if !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
        return Some("Use only lowercase letters, numbers and _.".to_string());
    }
    if !first.is_ascii_lowercase() {
        return Some("Start the name with a letter.".to_string());
    }
    if name.len() > MAX_NAME_LENGTH {
        return Some(format!("Use at most {} characters.", MAX_NAME_LENGTH));
    }
    // Asking Rhai keeps this right when it gains a keyword.
    let usable = ENGINE.compile(format!("import \"m\" as {name}; let {name} = 1; {name}::f();")).is_ok();
    (!usable).then(|| format!("`{}` means something in Rhai, so it can't be a module's name.", name))
}

/// Where an import leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ModulePath {
    BuiltIn(String),
    Provided { provider: String, path: String },
}

impl ModulePath {
    pub fn parse(name: &str) -> Result<ModulePath, String> {
        let Some((provider, path)) = name.split_once('/') else {
            return Ok(ModulePath::BuiltIn(name.to_string()));
        };
        match std::iter::once(provider).chain(path.split('/')).find_map(name_problem) {
            Some(problem) => Err(format!("`{}` isn't a module's name. {}", name, problem)),
            None => Ok(ModulePath::Provided { provider: provider.to_string(),
                                              path: path.to_string() }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_names_are_fine() {
        for name in ["lab", "a", "my_lab_2", "table", "x1", &"a".repeat(64)] {
            assert_eq!(name_problem(name), None, "{name}");
        }
    }

    #[test]
    fn names_that_break_an_import_are_refused() {
        for name in ["", "Lab", "my-lab", "my lab", "2lab", "_lab", "lab.rhai", "../lab", "lab/x", "läb", "лаб", "lab\n",
                     "fn", "let", "import", "as", "private", "this", "async", "match", &"a".repeat(65)]
        {
            assert!(name_problem(name).is_some(), "{name:?}");
        }
    }

    #[test]
    fn a_slash_names_a_provider() {
        assert_eq!(ModulePath::parse("table"), Ok(ModulePath::BuiltIn("table".into())));
        assert_eq!(ModulePath::parse("fluster/lab"),
                   Ok(ModulePath::Provided { provider: "fluster".into(),
                                             path: "lab".into() }));
        for name in ["fluster/", "/lab", "fluster/../lab", "fluster//lab", "http://x", "fluster/lab.rhai"] {
            assert!(ModulePath::parse(name).is_err(), "{name}");
        }
    }
}
