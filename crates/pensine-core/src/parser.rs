//! Markdown parser with wiki-links support

use pulldown_cmark::{Parser, Event};
use regex::Regex;

pub fn parse_markdown(content: &str) -> Vec<String> {
    let parser = Parser::new(content);
    let mut links = Vec::new();
    let re = Regex::new(r"\[\[([^\]]+)\]\]").unwrap();

    for event in parser {
        if let Event::Text(text) = event {
            // Extract [[wiki-links]]
            for cap in re.captures_iter(&text) {
                links.push(cap[1].to_string());
            }
        }
    }

    links
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_wiki_links() {
        let content = "This is a [[link]] to another [[page]].";
        let links = parse_markdown(content);
        assert_eq!(links, vec!["link", "page"]);
    }
}
