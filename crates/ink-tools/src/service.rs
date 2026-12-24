//! What the service is, for agents: the MCP instructions, the A2A card,
//! the OpenAPI description and the top of `llms.txt`.

use agent_surface::{Link, Paths, Service, TokenHelp};

/// The service of the registry.
pub const SERVICE: Service = Service {
    name: "inkoranyamuga",
    title: "Inkoranyamuga",
    version: "1.0.0",
    summary: "A glossary of information-technology terms in Kinyarwanda, with English and French equivalents.",
    instructions: "Inkoranyamuga is a glossary of more than 1,600 information-technology terms in Kinyarwanda, the language of Rwanda. Each entry has a Kinyarwanda term (headword_kin), its English and French equivalents, a definition written in Kinyarwanda (there is no English definition), a domain whose name is in Kinyarwanda, and the page of the entry in the source book. The entries come from the book \"Inkoranyamuga y'ikoranabuhanga\" (2026), published by the Rwanda Cultural Heritage Academy (RCHA); this service is an independent project. To translate an exact English or French term, or to explain an IT concept with its Kinyarwanda headword and definition, call translate_term. To find the glossary terms in an English or French text, call find_terms; to check the terms of a Kinyarwanda translation, call check_translation; to suggest terms while a person types, call suggest_terms. For part of a word, a spelling that may be wrong, a Kinyarwanda word, or when translate_term finds nothing, call search_terms: its results are similar terms, not translations. get_term reads one entry by its entry_id; list_domains gives the domain names. An empty result means that the glossary has no such term: say so, and do not invent a translation. A coding agent that a person asks to connect this dictionary follows /setup.md. No API key is needed. Without a key: 30 requests a minute and at most 20 results a page. With a free API key (page /get-api-key of this site): 120 requests a minute and at most 100 results a page.",
    provider: Some(Link {
        title: "Inkoranyamuga",
        url: "https://github.com/adusingi/inkoranyamuga",
    }),
    links: &[Link {
        title: "The source book, published by the Rwanda Cultural Heritage Academy (RCHA)",
        url: "https://www.rwandaheritage.gov.rw/fileadmin/user_upload/RCHA/Publications/Published_Books/Inkoranyamuga_y_ikoranabuhanga.pdf",
    }],
    token: TokenHelp {
        how: "Optional. Get a free API key at /get-api-key, then send it as Authorization: Bearer <key> or X-API-Key: <key> for 120 requests a minute and 100 results a page.",
        variable: "INKORANYAMUGA_API_KEY",
        challenge: "Bearer realm=\"inkoranyamuga\"",
    },
    paths: Paths::DEFAULT,
};
