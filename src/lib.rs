//! Arrange AI Agents and Skills: the Library tab's lists, details, grouping and row tools, and each open editor's blocks, field order, labels and action row.
//! Tenko reads, saves and publishes every agent and skill and keeps every field. Switching layouts keeps editor contents intact. The shortcuts never run, save or publish a skill.
use tenko_layout_sdk::bindings;

fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "editor" => &["previous", "next", "skills"],
        "author" => &["skills", "agents", "previous", "next"],
        _ => &["agents", "skills"],
    }
}

// One layout of the panel. Tenko fills every row and field from your library and runs every button.
// While a layout is in use, the panel shows a Library tab first, in place of the empty page.
struct View {
    // The Library tab's two lists, in order: "agent-list" (your agents) and "skill-list" (your skills).
    lists: [&'static str; 2],
    // Details after each name, in order: "description", "model" (Claude model), "effort" (Claude effort)
    // and "color". At most four, each once. Empty shows the names alone. Tenko keeps its column titles:
    // a header that differs follows the title in the column's tooltip.
    columns: &'static [(&'static str, &'static str)],
    // Group each list by Claude model: Tenko's models in its order, then others by name, then "No model".
    by_model: bool,
    // Each library row's tools, in order: "open" (open in an editor tab, always there) and "reveal"
    // (Open in Explorer). Double-clicking a row also opens it.
    row_tools: &'static [&'static str],
    // An open editor's blocks below its action row, in order: "path" (the file path), "publish"
    // (Publish to, in development builds only), "editor" (the fields) and "instructions". The fields and
    // the instructions always show. A block left out is hidden, never removed, so nothing typed is lost.
    blocks: &'static [&'static str],
    // The fields, in order, each with its label: "name", "description", "model", "effort" and "color",
    // all five, each once, because Save writes every field. Labels show as written. Other frontmatter
    // fields follow them.
    fields: &'static [(&'static str, &'static str)],
    // Open in Explorer in the action row, before Save, which stays rightmost. A library row shows its tools
    // only under the pointer, so this button is how the keyboard reaches Open in Explorer.
    reveal: bool,
}

// Tenko's own editor: the file path, Publish to, the fields and the instructions, with Save and Open in
// Explorer. The library lists agents, then skills, by name.
const LIBRARY: View = View {
    lists: ["agent-list", "skill-list"],
    columns: &[],
    by_model: false,
    row_tools: &["open"],
    blocks: &["path", "publish", "editor", "instructions"],
    fields: &[("name", "Name"), ("description", "Description"), ("model", "Claude Model"), ("effort", "Claude Effort"), ("color", "Color")],
    reveal: true,
};

// Writing first: the instructions directly under the action row, then the fields and Publish to, without
// the file path. Each library row shows its description and offers Open in Explorer.
const EDITOR: View = View {
    lists: ["agent-list", "skill-list"],
    columns: &[("description", "Description")],
    by_model: false,
    row_tools: &["open", "reveal"],
    blocks: &["instructions", "editor", "publish"],
    fields: &[("name", "Name"), ("description", "Description"), ("model", "Model"), ("effort", "Effort"), ("color", "Color")],
    reveal: true,
};

// Skills first with every detail, grouped by Claude model. The editor shows the path and the fields above
// the instructions, with Publish to last.
const AUTHOR: View = View {
    lists: ["skill-list", "agent-list"],
    columns: &[("description", "Description"), ("model", "Claude model"), ("effort", "Claude effort"), ("color", "Color")],
    by_model: true,
    row_tools: &["open", "reveal"],
    blocks: &["path", "editor", "instructions", "publish"],
    fields: &[("name", "Name"), ("description", "Description"), ("model", "Claude model"), ("effort", "Claude effort"), ("color", "Color")],
    reveal: true,
};

fn view(layout: &str) -> &'static View {
    match layout {
        "editor" => &EDITOR,
        "author" => &AUTHOR,
        _ => &LIBRARY,
    }
}

// Button, short caption and public icon: "open" ("edit" or "external-link"), "reveal" ("folder") and
// "save" ("check-circle"). A caption makes the button icon-only and follows Tenko's description in its
// tooltip. Empty values keep Tenko's own button. An icon needs a caption.
const LOOKS: &[(&str, &str, &str)] = &[("open", "", ""), ("reveal", "", ""), ("save", "", "")];

// True when a name appears twice.
fn repeated(names: &[&str]) -> bool {
    names.iter().enumerate().any(|(at, name)| names[..at].contains(name))
}

// A caption Tenko accepts: up to 36 characters, starting with a letter or digit, without spaces around it.
// Tenko also refuses symbols other than . , ' ( ) & + / - and the curly apostrophe.
fn caption(text: &str) -> Result<&str, String> {
    let fits = text.chars().count() <= 36 && text.trim() == text && text.chars().next().is_some_and(char::is_alphanumeric);
    if fits { Ok(text) } else { Err(format!("Invalid caption: {text}")) }
}

// Declare the panel after the shortcuts: the library's details and lists, then an editor's blocks. No
// name, description, path or instruction is sent.
fn declare(view: &View) -> Result<Vec<String>, String> {
    // A misspelt, repeated or missing name fails the render, so the panel never changes without notice.
    let details: Vec<&str> = view.columns.iter().map(|column| column.0).collect();
    if details.iter().any(|field| !["description", "model", "effort", "color"].contains(field)) || repeated(&details) {
        return Err("Unknown or repeated library detail".into());
    }
    if view.lists.iter().any(|list| !["agent-list", "skill-list"].contains(list)) || repeated(&view.lists) {
        return Err("The library lists are agent-list and skill-list, each once".into());
    }
    if view.row_tools.iter().any(|tool| !["open", "reveal"].contains(tool)) || repeated(view.row_tools) || !view.row_tools.contains(&"open") {
        return Err("Library row tools are open, always, and reveal, each once".into());
    }
    if view.blocks.iter().any(|block| !["path", "publish", "editor", "instructions"].contains(block)) || repeated(view.blocks)
        || !view.blocks.contains(&"editor") || !view.blocks.contains(&"instructions") {
        return Err("Editor blocks are path, publish, editor and instructions, the last two always".into());
    }
    let fields: Vec<&str> = view.fields.iter().map(|field| field.0).collect();
    if fields.len() != 5 || fields.iter().any(|field| !["name", "description", "model", "effort", "color"].contains(field)) || repeated(&fields) {
        return Err("The editor shows name, description, model, effort and color, each once".into());
    }
    if LOOKS.iter().any(|look| !["open", "reveal", "save"].contains(&look.0)) {
        return Err("Unknown button in LOOKS".into());
    }
    let mut nodes = vec![node("view", "column", None, "{}")];
    nodes.push(node("columns", "row", Some("view"), "{}"));
    for &(field, header) in view.columns {
        nodes.push(node(&format!("columns.{field}"), "text", Some("columns"), &text(header)?));
    }
    for list in view.lists {
        nodes.push(node(list, "column", Some("view"), "{}"));
        if view.by_model {
            nodes.push(node(&format!("{list}.by-model"), "row", Some(list), "{}"));
        }
        // The item row stays the list's last child, with its tools. It takes no decision.
        let row = format!("{list}.row");
        nodes.push(node(&row, "row", Some(list), "{}"));
        let lane = format!("{row}.tools");
        nodes.push(node(&lane, "row", Some(&row), "{}"));
        for &tool in view.row_tools {
            nodes.push(node(&format!("{row}.{tool}"), "button", Some(&lane), &button(tool, None)?));
        }
    }
    for &block in view.blocks {
        if block != "editor" {
            // Tenko draws the block in this place.
            nodes.push(node(block, "row", Some("view"), "{}"));
            continue;
        }
        // The fields with their labels, then Save and Open in Explorer, which Tenko draws before Save.
        nodes.push(node("editor", "column", Some("view"), "{}"));
        for &(field, label) in view.fields {
            nodes.push(node(&format!("editor.{field}"), "text", Some("editor"), &text(label)?));
        }
        nodes.push(node("editor.actions", "actions", Some("editor"), "{}"));
        nodes.push(node("editor.save", "button", Some("editor.actions"), &button("save", Some("affirmative"))?));
        if view.reveal {
            nodes.push(node("editor.tools", "row", Some("editor"), "{}"));
            nodes.push(node("editor.reveal", "button", Some("editor.tools"), &button("reveal", None)?));
        }
    }
    Ok(nodes)
}

// A button for one slot: Tenko's own, or icon-only with its caption and icon from LOOKS.
fn button(slot: &str, decision: Option<&str>) -> Result<String, String> {
    let &(_, look, icon) = LOOKS.iter().find(|look| look.0 == slot).unwrap_or(&("", "", ""));
    let icons: &[&str] = match slot {
        "open" => &["edit", "external-link"],
        "reveal" => &["folder"],
        _ => &["check-circle"],
    };
    if !icon.is_empty() && (look.is_empty() || !icons.contains(&icon)) {
        return Err(format!("Unknown {slot} icon, or an icon without a caption"));
    }
    let label = if look.is_empty() { slot } else { caption(look)? };
    let mut props = format!("{{\"action\":{},\"label\":{}", quote(slot), quote(label));
    if let Some(decision) = decision {
        props += &format!(",\"decision\":{}", quote(decision));
    }
    if !look.is_empty() {
        props += ",\"iconOnly\":true";
        if !icon.is_empty() {
            props += &format!(",\"icon\":{}", quote(icon));
        }
    }
    props.push('}');
    Ok(props)
}

// A caption node's props.
fn text(header: &str) -> Result<String, String> {
    Ok(format!("{{\"text\":{}}}", quote(caption(header)?)))
}

// One node of the declaration. `props` is already JSON.
fn node(id: &str, kind: &str, parent: Option<&str>, props: &str) -> String {
    let parent = parent.map_or_else(|| "null".to_string(), quote);
    format!("{{\"id\":{},\"kind\":{},\"parent\":{},\"props\":{}}}", quote(id), quote(kind), parent, props)
}

// One JSON string.
fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// The reply: the shortcut row, then the layout's declaration where the panel reads one.
fn reply(props: &str) -> Result<String, String> {
    // The shortcut row, exactly as this plugin has always sent it. Older desktops get only this.
    let toolbar = tenko_layout_sdk::render(props, tools)?;
    let Some(input) = json::parse(props) else { return Ok(toolbar) };
    if input.get("panelToolbarVersion").whole() != Some(1)
        || !input.get("panelViewVersion").whole().is_some_and(|version| version >= 1) {
        return Ok(toolbar);
    }
    let nodes = declare(view(input.get("settings").get("layout").text().unwrap_or_default()))?;
    // The declaration is a second root after the shortcut row, in the same node list.
    let end = toolbar.rfind(']').ok_or("Invalid shortcut row")?;
    Ok(format!("{},{}{}", &toolbar[..end], nodes.join(","), &toolbar[end..]))
}

struct Panel;

impl bindings::exports::nucleus::public_widget::widget::Guest for Panel {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        reply(&props)
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> { Ok(None) }
}

bindings::export!(Panel with_types_in bindings);

// The render input, read without a JSON library: this project depends only on Tenko's layout SDK, which
// has already parsed the same text. Nothing here needs editing to change a layout.
mod json {
    // A JSON value, kept only as far as the panel reads it.
    pub enum Json {
        Object(Vec<(String, Json)>),
        Text(String),
        // A whole number from 0 up, the way the host sends versions.
        Whole(u64),
        Other,
    }

    static MISSING: Json = Json::Other;

    impl Json {
        // The member with this name (the last one when a name repeats), or nothing.
        pub fn get(&self, key: &str) -> &Json {
            match self {
                Json::Object(members) => members.iter().rev().find(|member| member.0 == key).map_or(&MISSING, |member| &member.1),
                _ => &MISSING,
            }
        }

        pub fn whole(&self) -> Option<u64> {
            if let Json::Whole(number) = self { Some(*number) } else { None }
        }

        pub fn text(&self) -> Option<&str> {
            if let Json::Text(text) = self { Some(text.as_str()) } else { None }
        }
    }

    // A whole JSON document, or nothing when the text is not one.
    pub fn parse(text: &str) -> Option<Json> {
        let mut reader = Reader { bytes: text.as_bytes(), at: 0 };
        let value = reader.value(0)?;
        reader.space();
        (reader.at == reader.bytes.len()).then_some(value)
    }

    struct Reader<'a> {
        bytes: &'a [u8],
        at: usize,
    }

    impl Reader<'_> {
        fn peek(&self) -> Option<u8> {
            self.bytes.get(self.at).copied()
        }

        fn space(&mut self) {
            while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
                self.at += 1;
            }
        }

        fn eat(&mut self, byte: u8) -> bool {
            self.space();
            let found = self.peek() == Some(byte);
            if found {
                self.at += 1;
            }
            found
        }

        fn value(&mut self, depth: u32) -> Option<Json> {
            // The SDK's parser stops at 128 levels too.
            if depth > 128 {
                return None;
            }
            self.space();
            match self.peek()? {
                b'{' => {
                    self.at += 1;
                    let mut members = Vec::new();
                    if self.eat(b'}') {
                        return Some(Json::Object(members));
                    }
                    loop {
                        self.space();
                        let key = self.string()?;
                        if !self.eat(b':') {
                            return None;
                        }
                        members.push((key, self.value(depth + 1)?));
                        if !self.eat(b',') {
                            return self.eat(b'}').then_some(Json::Object(members));
                        }
                    }
                }
                b'[' => {
                    self.at += 1;
                    if self.eat(b']') {
                        return Some(Json::Other);
                    }
                    loop {
                        self.value(depth + 1)?;
                        if !self.eat(b',') {
                            return self.eat(b']').then_some(Json::Other);
                        }
                    }
                }
                b'"' => self.string().map(Json::Text),
                b't' => self.word("true"),
                b'f' => self.word("false"),
                b'n' => self.word("null"),
                _ => self.number(),
            }
        }

        fn word(&mut self, word: &str) -> Option<Json> {
            let found = self.bytes[self.at..].starts_with(word.as_bytes());
            if found {
                self.at += word.len();
            }
            found.then_some(Json::Other)
        }

        // Only plain digits make a whole number. A sign, a fraction or an exponent is something else.
        fn number(&mut self) -> Option<Json> {
            let start = self.at;
            while matches!(self.peek(), Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) {
                self.at += 1;
            }
            let token = std::str::from_utf8(&self.bytes[start..self.at]).ok()?;
            if token.is_empty() {
                return None;
            }
            if !token.bytes().all(|byte| byte.is_ascii_digit()) {
                return Some(Json::Other);
            }
            Some(token.parse::<u64>().map_or(Json::Other, Json::Whole))
        }

        fn string(&mut self) -> Option<String> {
            if self.peek() != Some(b'"') {
                return None;
            }
            self.at += 1;
            let mut text = String::new();
            loop {
                let start = self.at;
                while !matches!(self.peek(), Some(b'"' | b'\\') | None) {
                    self.at += 1;
                }
                text.push_str(std::str::from_utf8(&self.bytes[start..self.at]).ok()?);
                if self.peek()? == b'"' {
                    self.at += 1;
                    return Some(text);
                }
                self.at += 1;
                let escape = self.peek()?;
                self.at += 1;
                text.push(match escape {
                    b'"' => '"',
                    b'\\' => '\\',
                    b'/' => '/',
                    b'b' => '\u{8}',
                    b'f' => '\u{c}',
                    b'n' => '\n',
                    b'r' => '\r',
                    b't' => '\t',
                    b'u' => self.unicode()?,
                    _ => return None,
                });
            }
        }

        fn hex(&mut self) -> Option<u32> {
            let digits = std::str::from_utf8(self.bytes.get(self.at..self.at + 4)?).ok()?;
            if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return None;
            }
            self.at += 4;
            u32::from_str_radix(digits, 16).ok()
        }

        // A \u escape. A high surrogate pairs with the low one after it.
        fn unicode(&mut self) -> Option<char> {
            let first = self.hex()?;
            if !(0xD800..0xDC00).contains(&first) {
                return char::from_u32(first);
            }
            if self.bytes.get(self.at..self.at + 2)? != b"\\u" {
                return None;
            }
            self.at += 2;
            let low = self.hex()?;
            if !(0xDC00..0xE000).contains(&low) {
                return None;
            }
            char::from_u32(0x10000 + ((first - 0xD800) << 10) + (low - 0xDC00))
        }
    }
}
