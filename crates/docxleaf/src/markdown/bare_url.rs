#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BareUrl {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) run_end: usize,
    pub(super) needs_scheme: bool,
}

const SCHEMES: [&str; 3] = ["http://", "https://", "ftp://"];
const WEB: &str = "www.";
const OUTSIDE_ADDRESS: [char; 9] = ['"', '<', '>', '\\', '^', '`', '{', '}', '|'];

pub(super) fn bare_urls(text: &str) -> Vec<BareUrl> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let before = index.checked_sub(1).and_then(|at| bytes.get(at)).copied();
        let rest = bytes.get(index..).unwrap_or_default();
        let prefix = if before.is_some_and(|byte| byte.is_ascii_alphabetic()) {
            None
        } else if let Some(scheme) = SCHEMES
            .iter()
            .find(|scheme| starts_with_ignoring_case(rest, scheme))
        {
            Some((scheme.len(), false))
        } else if !before.is_some_and(|byte| byte.is_ascii_digit())
            && starts_with_ignoring_case(rest, WEB)
        {
            Some((WEB.len(), true))
        } else {
            None
        };
        let Some((prefix, needs_scheme)) = prefix else {
            index = index.saturating_add(1);
            continue;
        };
        let body_start = index.saturating_add(prefix);
        let run_end = text
            .get(body_start..)
            .and_then(|body| body.find(|c: char| c.is_whitespace() || c == '<'))
            .map_or(text.len(), |at| body_start.saturating_add(at));
        let address_end = text
            .get(body_start..run_end)
            .and_then(|body| body.find(OUTSIDE_ADDRESS))
            .map_or(run_end, |at| body_start.saturating_add(at));
        let end = trim_trailing(text, body_start, address_end);
        if end > body_start {
            found.push(BareUrl {
                start: index,
                end,
                run_end,
                needs_scheme,
            });
            index = end;
        } else {
            index = body_start;
        }
    }
    found
}

fn starts_with_ignoring_case(bytes: &[u8], prefix: &str) -> bool {
    bytes
        .get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix.as_bytes()))
}

fn trim_trailing(text: &str, start: usize, mut end: usize) -> usize {
    let url = text.get(start..end).unwrap_or_default();
    let opening = url.matches('(').count();
    let mut closing = url.matches(')').count();
    while end > start {
        let url = text.get(start..end).unwrap_or_default();
        let Some(last) = url.chars().next_back() else {
            break;
        };
        let shorter = end.saturating_sub(last.len_utf8());
        end = match last {
            '?' | '!' | '.' | ',' | ':' | '*' | '_' | '~' | '\'' | '"' => shorter,
            ')' if closing > opening => {
                closing = closing.saturating_sub(1);
                shorter
            }
            ';' => match entity_start(url) {
                Some(at) => start.saturating_add(at),
                None => break,
            },
            _ => break,
        };
    }
    end
}

fn entity_start(url: &str) -> Option<usize> {
    let body = url.strip_suffix(';')?;
    let name_start = body
        .rfind(|c: char| !c.is_ascii_alphanumeric())
        .map_or(0, |at| at.saturating_add(1));
    let ampersand = name_start.checked_sub(1)?;
    (name_start < body.len() && body.get(ampersand..name_start) == Some("&")).then_some(ampersand)
}
