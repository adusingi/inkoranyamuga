//! The parts that the API page templates draw: text with code, code tabs,
//! and the same request in five languages.

/// A piece of text: plain, or code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seg {
    /// Whether it is shown as code.
    pub code: bool,
    /// The text.
    pub text: String,
}

/// Text in which `` `code` `` is code.
pub fn text(source: &str) -> Vec<Seg> {
    source
        .split('`')
        .enumerate()
        .filter(|(_, part)| !part.is_empty())
        .map(|(i, part)| Seg {
            code: i % 2 == 1,
            text: part.to_owned(),
        })
        .collect()
}

/// One tab of a code box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    /// The tab name; for answers, the status (`200`) first.
    pub label: String,
    /// The status of an answer tab, else empty.
    pub status: String,
    /// The code.
    pub code: String,
}

/// A code tab without status.
pub fn tab(label: &str, code: impl Into<String>) -> Tab {
    Tab {
        label: label.to_owned(),
        status: String::new(),
        code: code.into(),
    }
}

/// The request in five languages, with a key.
pub fn samples(url: &str) -> Vec<Tab> {
    let key = "ink_live_YOUR_API_KEY";
    vec![
        tab(
            "Shell",
            format!(
                "curl --request GET \\\n  --url '{url}' \\\n  --header 'accept: application/json' \\\n  --header 'Authorization: Bearer {key}'"
            ),
        ),
        tab(
            "Node",
            format!(
                "const res = await fetch(\"{url}\", {{\n  headers: {{\n    accept: \"application/json\",\n    Authorization: \"Bearer {key}\",\n  }},\n}});\nconsole.log(await res.json());"
            ),
        ),
        tab(
            "Python",
            format!(
                "import requests\n\nres = requests.get(\n    \"{url}\",\n    headers={{\n        \"accept\": \"application/json\",\n        \"Authorization\": \"Bearer {key}\",\n    }},\n)\nprint(res.json())"
            ),
        ),
        tab(
            "Ruby",
            format!(
                "require \"uri\"\nrequire \"net/http\"\n\nurl = URI(\"{url}\")\nhttp = Net::HTTP.new(url.host, url.port)\nhttp.use_ssl = url.scheme == \"https\"\n\nreq = Net::HTTP::Get.new(url)\nreq[\"accept\"] = \"application/json\"\nreq[\"Authorization\"] = \"Bearer {key}\"\n\nputs http.request(req).read_body"
            ),
        ),
        tab(
            "PHP",
            format!(
                "<?php\n$curl = curl_init();\ncurl_setopt_array($curl, [\n  CURLOPT_URL => \"{url}\",\n  CURLOPT_RETURNTRANSFER => true,\n  CURLOPT_HTTPHEADER => [\n    \"accept: application/json\",\n    \"Authorization: Bearer {key}\",\n  ],\n]);\necho curl_exec($curl);"
            ),
        ),
    ]
}

/// A `POST` request with the JSON `body` in five languages, with a key.
pub fn post_samples(url: &str, body: &str) -> Vec<Tab> {
    let key = "ink_live_YOUR_API_KEY";
    let quoted = body.replace('\\', "\\\\").replace('"', "\\\"");
    vec![
        tab(
            "Shell",
            format!(
                "curl --request POST \\\n  --url '{url}' \\\n  --header 'content-type: application/json' \\\n  --header 'Authorization: Bearer {key}' \\\n  --data '{}'",
                body.replace('\'', "'\\''")
            ),
        ),
        tab(
            "Node",
            format!(
                "const res = await fetch(\"{url}\", {{\n  method: \"POST\",\n  headers: {{\n    \"content-type\": \"application/json\",\n    Authorization: \"Bearer {key}\",\n  }},\n  body: JSON.stringify({body}),\n}});\nconsole.log(await res.json());"
            ),
        ),
        tab(
            "Python",
            format!(
                "import requests\n\nres = requests.post(\n    \"{url}\",\n    json={body},\n    headers={{\"Authorization\": \"Bearer {key}\"}},\n)\nprint(res.json())"
            ),
        ),
        tab(
            "Ruby",
            format!(
                "require \"uri\"\nrequire \"net/http\"\n\nurl = URI(\"{url}\")\nhttp = Net::HTTP.new(url.host, url.port)\nhttp.use_ssl = url.scheme == \"https\"\n\nreq = Net::HTTP::Post.new(url)\nreq[\"content-type\"] = \"application/json\"\nreq[\"Authorization\"] = \"Bearer {key}\"\nreq.body = \"{quoted}\"\n\nputs http.request(req).read_body"
            ),
        ),
        tab(
            "PHP",
            format!(
                "<?php\n$curl = curl_init();\ncurl_setopt_array($curl, [\n  CURLOPT_URL => \"{url}\",\n  CURLOPT_RETURNTRANSFER => true,\n  CURLOPT_POST => true,\n  CURLOPT_POSTFIELDS => '{}',\n  CURLOPT_HTTPHEADER => [\n    \"content-type: application/json\",\n    \"Authorization: Bearer {key}\",\n  ],\n]);\necho curl_exec($curl);",
                body.replace('\\', "\\\\").replace('\'', "\\'")
            ),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backticks_mark_code() {
        let segs = text("Use `q` or `letter`.");
        let shown: Vec<(bool, &str)> = segs.iter().map(|s| (s.code, s.text.as_str())).collect();
        assert_eq!(
            shown,
            [
                (false, "Use "),
                (true, "q"),
                (false, " or "),
                (true, "letter"),
                (false, ".")
            ]
        );
    }
}
