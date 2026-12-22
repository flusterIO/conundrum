//! Where notes compiled by `cdrm` get the modules they import.
//!
//! With `--provider fluster=http://localhost:4000`, `import "fluster/lab" as lab;` asks
//! `http://localhost:4000/module/lab`. Without any `--provider`, every provider name is answered
//! from files: `lab.rhai` near the note.

use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use conundrum_lang::ecosystem::modules::{
    module_name::module_name_problem,
    module_provider::{ModuleProvider, ModuleProviderError, set_fallback_module_provider, set_module_provider},
};

/// The most a module's answer may be; Conundrum refuses larger ones anyway.
const MAX_BYTES: u64 = 2 * 1024 * 1024;

static USES_PROVIDERS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Sets up the providers given with `--provider`, each `name=address`.
pub fn use_providers(arguments: &[String]) -> Result<(), String> {
    for argument in arguments {
        let (name, provider) = HttpProvider::from_argument(argument)?;
        set_module_provider(name, Arc::new(provider));
    }
    let _ = USES_PROVIDERS.set(!arguments.is_empty());
    Ok(())
}

/// Lets a note import the `.rhai` files in its folder, unless `--provider` was given. Reads them
/// again on every call, so call it before each compile.
pub fn use_modules_near(note: &Path) {
    let folder = note.parent().map(Path::to_path_buf).unwrap_or_default();
    use_files(FileProvider { folder,
                             recursive: false });
}

/// The same for a whole project: `.rhai` files anywhere in `folder`.
pub fn use_modules_in(folder: &Path) {
    use_files(FileProvider { folder: folder.to_path_buf(),
                             recursive: true });
}

fn use_files(provider: FileProvider) {
    if USES_PROVIDERS.get().copied().unwrap_or(false) {
        conundrum_lang::ecosystem::modules::module_registry::invalidate_all_modules();
    } else {
        set_fallback_module_provider(Some(Arc::new(provider)));
    }
}

fn failed(message: String) -> ModuleProviderError {
    ModuleProviderError::Failed { message }
}

struct FileProvider {
    folder: PathBuf,
    recursive: bool,
}

impl FileProvider {
    fn find(&self, folder: &Path, file_name: &str, found: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(folder) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                if self.recursive && !name.starts_with('.') && name != "node_modules" {
                    self.find(&path, file_name, found);
                }
            } else if name == file_name {
                found.push(path);
            }
        }
    }
}

impl ModuleProvider for FileProvider {
    fn module(&self, path: String) -> Result<Option<String>, ModuleProviderError> {
        // Names are checked before they get here; a file outside the folder must never be read.
        if module_name_problem(path.clone()).is_some() {
            return Ok(None);
        }
        let folder = if self.folder.as_os_str().is_empty() { Path::new(".") } else { &self.folder };
        let mut found = Vec::new();
        self.find(folder, &format!("{path}.rhai"), &mut found);
        found.sort();
        match found.as_slice() {
            [] => Ok(None),
            [file] => std::fs::read_to_string(file).map(Some)
                                                   .map_err(|e| failed(format!("{} can't be read: {}", file.display(), e))),
            [first, second, ..] => Err(failed(format!("there are two files for it, {} and {}.",
                                                      first.display(),
                                                      second.display()))),
        }
    }
}

struct HttpProvider {
    address: String,
    agent: ureq::Agent,
}

impl HttpProvider {
    fn from_argument(argument: &str) -> Result<(String, HttpProvider), String> {
        let example = "Write a provider as `--provider fluster=http://localhost:4000`.";
        let (name, address) = argument.split_once('=').ok_or(example)?;
        if let Some(problem) = module_name_problem(name.to_string()) {
            return Err(format!("`{name}` can't be a provider's name. {problem}"));
        }
        let uri: ureq::http::Uri = address.parse().map_err(|_| format!("`{address}` isn't an address. {example}"))?;
        let host = uri.host().unwrap_or_default().trim_matches(['[', ']']);
        let this_computer = host == "localhost"
                            || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
        match uri.scheme_str() {
            Some("https") => {}
            Some("http") if this_computer => {}
            Some("http") => return Err(format!("`{address}` needs https, because it isn't on this computer.")),
            _ => return Err(format!("`{address}` isn't an http address. {example}")),
        }
        let agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(5)))
                                                 .max_redirects(0)
                                                 .max_redirects_will_error(false)
                                                 .http_status_as_error(false)
                                                 .build()
                                                 .into();
        Ok((name.to_string(),
            HttpProvider { address: address.trim_end_matches('/').to_string(),
                           agent }))
    }
}

impl ModuleProvider for HttpProvider {
    fn module(&self, path: String) -> Result<Option<String>, ModuleProviderError> {
        let url = format!("{}/module/{}", self.address, path);
        let mut response = self.agent.get(&url).call().map_err(|e| failed(format!("{url} didn't answer: {e}")))?;
        match response.status().as_u16() {
            200 => {
                let mut bytes = Vec::new();
                response.body_mut()
                        .as_reader()
                        .take(MAX_BYTES)
                        .read_to_end(&mut bytes)
                        .map_err(|e| failed(format!("{url} stopped answering: {e}")))?;
                String::from_utf8(bytes).map(Some).map_err(|_| failed(format!("{url} didn't answer with text.")))
            }
            404 => Ok(None),
            status => Err(failed(format!("{url} answered with status {status}."))),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{io::Write, net::TcpListener};

    use super::*;

    fn folder(files: &[(&str, &str)]) -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        for (name, text) in files {
            let file = folder.path().join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        folder
    }

    #[test]
    fn finds_files_in_the_folder_only() {
        let root = folder(&[("notes/lab.rhai", "1"), ("secret.rhai", "2"), ("notes/deep/other.rhai", "3")]);
        let near = FileProvider { folder: root.path().join("notes"),
                                  recursive: false };
        assert_eq!(near.module("lab".into()).unwrap().as_deref(), Some("1"));
        for name in ["other", "secret", "../secret", "missing", "Lab"] {
            assert_eq!(near.module(name.into()).unwrap(), None, "{name}");
        }
    }

    #[test]
    fn a_project_is_searched_whole_and_repeats_are_reported() {
        let root = folder(&[("a/lab.rhai", "1"), ("b/lab.rhai", "2"), ("b/c/one.rhai", "3"), (".git/hidden.rhai", "4")]);
        let project = FileProvider { folder: root.path().to_path_buf(),
                                     recursive: true };
        assert_eq!(project.module("one".into()).unwrap().as_deref(), Some("3"));
        assert_eq!(project.module("hidden".into()).unwrap(), None);
        assert!(project.module("lab".into()).unwrap_err().to_string().contains("two files"));
    }

    /// Answers each request with the next of `answers`, and gives the paths asked for.
    fn server(answers: Vec<&'static str>) -> (String, std::thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let asked = std::thread::spawn(move || {
            answers.into_iter()
                   .map(|answer| {
                       let (mut stream, _) = listener.accept().unwrap();
                       let mut request = [0; 4096];
                       let read = stream.read(&mut request).unwrap();
                       stream.write_all(answer.as_bytes()).unwrap();
                       String::from_utf8_lossy(&request[..read]).split(' ').nth(1).unwrap_or_default().to_string()
                   })
                   .collect()
        });
        (address, asked)
    }

    #[test]
    fn asks_an_address() {
        let (address, asked) =
            server(vec!["HTTP/1.1 200 OK\r\nContent-Length: 13\r\nConnection: close\r\n\r\nfn f() { 42 }",
                        "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        "HTTP/1.1 500 Oops\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/x\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n\u{0}"]);
        let (name, provider) = HttpProvider::from_argument(&format!("fluster={address}/")).unwrap();
        assert_eq!(name, "fluster");
        assert_eq!(provider.module("lab".into()).unwrap().as_deref(), Some("fn f() { 42 }"));
        assert_eq!(provider.module("gone".into()).unwrap(), None);
        assert!(provider.module("x".into()).unwrap_err().to_string().contains("500"));
        assert!(provider.module("x".into()).unwrap_err().to_string().contains("302"));
        assert!(provider.module("x".into()).is_err(), "a cut-off answer");
        assert_eq!(asked.join().unwrap(), ["/module/lab", "/module/gone", "/module/x", "/module/x", "/module/x"]);
        assert!(provider.module("lab".into()).unwrap_err().to_string().contains("didn't answer"));
    }

    #[test]
    fn checks_the_argument() {
        for good in ["fluster=http://localhost:4000", "a=http://127.0.0.1:1", "a=http://[::1]:1", "a=https://example.com/x"] {
            assert!(HttpProvider::from_argument(good).is_ok(), "{good}");
        }
        for bad in ["fluster", "Fluster=http://localhost:1", "a=http://example.com", "a=file:///etc", "a=", "=http://localhost:1"] {
            assert!(HttpProvider::from_argument(bad).is_err(), "{bad}");
        }
    }
}
