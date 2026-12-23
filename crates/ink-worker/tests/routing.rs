//! Which code answers a path: every path of the agent registry, for every
//! method, reaches the agent surface and never a web page (404 or 405
//! page); the other paths outside `/api/` stay pages.
#![allow(missing_docs, reason = "tests")]

use ink_tools::REGISTRY;
use ink_worker::pages::{Page, route};
use ink_worker::surface::is_surface;

const METHODS: [&str; 8] = [
    "GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "BREW",
];

/// Every path that the registry serves: the documents, MCP, A2A, the API
/// prefix, and each tool route with its example values.
fn registry_paths() -> Vec<String> {
    let p = REGISTRY.service.paths;
    let mut paths: Vec<String> = [p.mcp, p.a2a, p.utcp, p.agent_card, p.llms, p.openapi, p.api]
        .map(str::to_owned)
        .to_vec();
    for tool in REGISTRY.tools {
        let mut path = tool.rest.path.to_owned();
        for param in tool.rest.path_params {
            path = path.replace(&format!("{{{}}}", param.name), param.example);
        }
        paths.push(path);
    }
    paths.push(format!("{}/nothing", p.api));
    paths
}

#[test]
fn every_registry_path_and_method_reaches_the_agent_surface() {
    for path in registry_paths() {
        assert!(is_surface(&path), "{path} is not on the surface");
        for method in METHODS {
            assert_eq!(
                route(method, &path, ""),
                None,
                "{method} {path} became a page"
            );
        }
    }
}

#[test]
fn the_pages_stay_pages() {
    for path in [
        "/",
        "/results",
        "/about",
        "/llms",
        "/mcp/",
        "/a2a/",
        "/utcp.json",
        "/.well-known/x",
    ] {
        assert!(!is_surface(path), "{path}");
        assert!(route("GET", path, "").is_some(), "{path}");
    }
    assert_eq!(route("POST", "/about", ""), Some(Page::MethodNotAllowed));
}
