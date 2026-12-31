//! The browse and search APIs return either a shelf continuation or commands
//! that append rows. Keep their tokens attached to the page they came from.
use serde_json::Value;

fn arr(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

pub fn continuation(section: &Value) -> Option<String> {
    arr(&section["continuations"]).iter().find_map(|entry| {
        entry["nextContinuationData"]["continuation"].as_str()
            .filter(|token| !token.is_empty()).map(str::to_owned)
    })
}

pub fn appended(v: &Value) -> Option<&Value> {
    ["onResponseReceivedActions", "onResponseReceivedEndpoints", "onResponseReceivedCommands"]
        .iter().flat_map(|key| arr(&v[*key])).find_map(|a| {
            let items = &a["appendContinuationItemsAction"]["continuationItems"];
            if !arr(items).is_empty() { Some(items) } else { None }
        })
}

pub fn search_sections(v: &Value) -> &Value {
    let tabs = arr(&v["contents"]["tabbedSearchResultsRenderer"]["tabs"]);
    let tab = tabs.iter().find(|t| t["tabRenderer"]["selected"] == true).or_else(|| {
        tabs.iter().find(|t| t["tabRenderer"]["content"]["sectionListRenderer"].is_object())
    });
    if let Some(tab) = tab {
        &tab["tabRenderer"]["content"]["sectionListRenderer"]
    } else {
        &v["contents"]["sectionListRenderer"]
    }
}

pub fn search_page_rows(v: &Value) -> (Vec<Value>, Option<String>) {
    search_rows(v, false)
}

/// Only the unfiltered search can mix in horizontal recommendations.
/// Their paging tokens must not replace the continuation for a vertical list.
pub fn lead_rows(v: &Value) -> Vec<Value> {
    search_rows(v, true).0
}

fn search_rows(v: &Value, include_carousels: bool) -> (Vec<Value>, Option<String>) {
    let mut rows = vec![];
    let mut token = None;
    let more = &v["continuationContents"];
    let mut section = search_sections(v);
    if !section.is_object() {
        section = if more["musicShelfContinuation"].is_object() {
            &more["musicShelfContinuation"]
        } else {
            &more["sectionListContinuation"]
        };
    }
    let items = if section.is_object() { &section["contents"] } else { appended(v).unwrap_or(&Value::Null) };
    for s in arr(items) {
        if s["musicResponsiveListItemRenderer"].is_object() || s["musicTwoRowItemRenderer"].is_object() {
            rows.push(s.clone());
        }
        if include_carousels {
            rows.extend(arr(&s["musicCarouselShelfRenderer"]["contents"]).iter().cloned());
        }
        for key in ["musicShelfRenderer", "itemSectionRenderer", "musicCardShelfRenderer"] {
            let shelf = &s[key];
            if !shelf.is_object() { continue; }
            let contents = arr(&shelf["contents"]);
            for row in contents {
                if row["musicShelfRenderer"].is_object() {
                    let inner = &row["musicShelfRenderer"];
                    let children = arr(&inner["contents"]);
                    rows.extend(children.iter().cloned());
                    token = token.or_else(|| continuation(inner)).or_else(|| item_token(children));
                } else if row["musicCarouselShelfRenderer"].is_object() {
                    if include_carousels {
                        rows.extend(arr(&row["musicCarouselShelfRenderer"]["contents"]).iter().cloned());
                    }
                } else {
                    rows.push(row.clone());
                }
            }
            token = token.or_else(|| continuation(shelf)).or_else(|| item_token(contents));
        }
    }
    (rows, token.or_else(|| continuation(section)).or_else(|| item_token(arr(items))))
}

/// Only use playback endpoints belonging to the row itself, never its menu
/// (which may contain a different track or a radio seed).
pub fn playback_id(row: &Value) -> Option<&str> {
    let endpoint = &row["overlay"]["musicItemThumbnailOverlayRenderer"]["content"]["musicPlayButtonRenderer"]["playNavigationEndpoint"];
    [&row["navigationEndpoint"], endpoint, &row["onTap"]].iter()
        .find_map(|n| n["watchEndpoint"]["videoId"].as_str().filter(|id| !id.is_empty()))
}

pub fn merge<T>(rows: &mut Vec<T>, extra: impl IntoIterator<Item = T>, id: impl Fn(&T) -> &str) {
    let mut seen = std::collections::HashSet::new();
    rows.extend(extra);
    rows.retain(|row| seen.insert(id(row).to_owned()));
}

/// The token of a trailing "load more" item: its command, or one of several. A playlist
/// sorted by votes also refreshes a popup there for someone who can vote (#1074).
pub fn item_token(items: &[Value]) -> Option<String> {
    items.iter().find_map(|i| {
        let more = &i["continuationItemRenderer"]["continuationEndpoint"];
        let commands = arr(&more["commandExecutorCommand"]["commands"]);
        std::iter::once(more).chain(commands).find_map(|c| c["continuationCommand"]["token"].as_str().filter(|s| !s.is_empty())).map(str::to_owned)
    })
}
