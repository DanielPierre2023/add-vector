//! Help → the project link: ADD Vector's GitHub repository (source code, issues and releases).
//! ADD has no website or chat server yet. The command returns the URL; the frontend opens it.

use serde_json::{Value, json};

use super::{CommandSpec, Result, always, cmd};

/// The app's id on GitHub.
pub const APP_ID: &str = "add-vector";

/// This app's source repository.
pub fn github_url() -> String {
    format!("https://github.com/DanielPierre2023/{APP_ID}")
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "help.github", "ADD Vector on GitHub", ["Help"], None, "{} → {url} source code, issues and releases", always, |_, _| url(github_url())),
        cmd!(query "help.links", "Links", [], None, "{} → {github}", always, |_, _| Ok(json!({ "github": github_url() }))),
    ]
}

fn url(u: String) -> Result<Value> {
    Ok(json!({ "url": u }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn links() {
        let mut s = Session::new();
        assert_eq!(s.execute("help.github", &json!({})).unwrap()["url"], "https://github.com/DanielPierre2023/add-vector");
        assert_eq!(s.execute("help.links", &json!({})).unwrap()["github"], "https://github.com/DanielPierre2023/add-vector");
        for gone in ["help.discord", "help.website", "help.appPage"] {
            assert!(s.execute(gone, &json!({})).is_err(), "{gone}: no community or website link");
        }
    }
}
