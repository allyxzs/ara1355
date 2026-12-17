//! Minimal JSON parser/serializer (standard library only).

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { Json::Str(s) => Some(s), _ => None }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self { Json::Num(n) => Some(*n), _ => None }
    }
    pub fn as_arr(&self) -> Option<&Vec<Json>> {
        match self { Json::Arr(a) => Some(a), _ => None }
    }
    pub fn to_string_compact(&self) -> String {
        match self {
            Json::Null => "null".to_string(),
            Json::Bool(b) => b.to_string(),
            Json::Num(n) => fmt_num(*n),
            Json::Str(s) => format!("\"{}\"", escape(s)),
            Json::Arr(a) => format!("[{}]", a.iter().map(|v| v.to_string_compact()).collect::<Vec<_>>().join(",")),
            Json::Obj(pairs) => format!("{{{}}}", pairs.iter()
                .map(|(k, v)| format!("\"{}\":{}", escape(k), v.to_string_compact()))
                .collect::<Vec<_>>().join(",")),
        }
    }
}

pub fn fmt_num(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        let s = format!("{:.4}", n);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn parse(input: &str) -> Result<Json, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut p = Parser { chars, pos: 0 };
    p.skip_ws();
    let v = p.value()?;
    p.skip_ws();
    if p.pos != p.chars.len() {
        return Err("trailing characters after JSON value".to_string());
    }
    Ok(v)
}

struct Parser { chars: Vec<char>, pos: usize }

impl Parser {
    fn skip_ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() { self.pos += 1; }
    }
    fn peek(&self) -> Result<char, String> {
        self.chars.get(self.pos).copied().ok_or_else(|| "unexpected end of JSON".to_string())
    }
    fn value(&mut self) -> Result<Json, String> {
        self.skip_ws();
        match self.peek()? {
            '{' => self.object(),
            '[' => self.array(),
            '"' => Ok(Json::Str(self.string()?)),
            't' => self.literal("true", Json::Bool(true)),
            'f' => self.literal("false", Json::Bool(false)),
            'n' => self.literal("null", Json::Null),
            _ => self.number(),
        }
    }
    fn literal(&mut self, word: &str, v: Json) -> Result<Json, String> {
        for ch in word.chars() {
            if self.peek()? != ch { return Err(format!("invalid literal, expected {word}")); }
            self.pos += 1;
        }
        Ok(v)
    }
    fn object(&mut self) -> Result<Json, String> {
        self.pos += 1;
        let mut pairs = Vec::new();
        self.skip_ws();
        if self.peek()? == '}' { self.pos += 1; return Ok(Json::Obj(pairs)); }
        loop {
            self.skip_ws();
            let key = self.string()?;
            self.skip_ws();
            if self.peek()? != ':' { return Err("expected ':' in object".to_string()); }
            self.pos += 1;
            let val = self.value()?;
            pairs.push((key, val));
            self.skip_ws();
            match self.peek()? {
                ',' => { self.pos += 1; }
                '}' => { self.pos += 1; return Ok(Json::Obj(pairs)); }
                c => return Err(format!("expected ',' or '}}', got '{c}'")),
            }
        }
    }
    fn array(&mut self) -> Result<Json, String> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek()? == ']' { self.pos += 1; return Ok(Json::Arr(items)); }
        loop {
            items.push(self.value()?);
            self.skip_ws();
            match self.peek()? {
                ',' => { self.pos += 1; }
                ']' => { self.pos += 1; return Ok(Json::Arr(items)); }
                c => return Err(format!("expected ',' or ']', got '{c}'")),
            }
        }
    }
    fn string(&mut self) -> Result<String, String> {
        if self.peek()? != '"' { return Err("expected string".to_string()); }
        self.pos += 1;
        let mut out = String::new();
        loop {
            let ch = self.peek()?;
            self.pos += 1;
            match ch {
                '"' => return Ok(out),
                '\\' => {
                    let e = self.peek()?;
                    self.pos += 1;
                    match e {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        'u' => {
                            let hex: String = (0..4).map(|_| { let c = self.chars.get(self.pos).copied().unwrap_or('0'); self.pos += 1; c }).collect();
                            let code = u32::from_str_radix(&hex, 16).map_err(|_| "invalid \\u escape".to_string())?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("invalid escape in string".to_string()),
                    }
                }
                c => out.push(c),
            }
        }
    }
    fn number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        while self.pos < self.chars.len()
            && matches!(self.chars[self.pos], '-' | '+' | '.' | 'e' | 'E' | '0'..='9') {
            self.pos += 1;
        }
        if start == self.pos { return Err("invalid JSON value".to_string()); }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().map(Json::Num).map_err(|_| format!("invalid number '{text}'"))
    }
}
