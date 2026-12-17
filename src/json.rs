// Minimal JSON parser/escaper (std only, zero crates).
#[derive(Clone, Debug, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }
impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        if let Value::Obj(pairs) = self { pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v) } else { None }
    }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
    pub fn as_f64(&self) -> Option<f64> { if let Value::Num(n) = self { Some(*n) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(a) = self { Some(a) } else { None } }
}
pub fn esc(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c) }
    }
    out
}
struct P { chars: Vec<char>, i: usize }
impl P {
    fn ws(&mut self) { while self.i < self.chars.len() && self.chars[self.i].is_whitespace() { self.i += 1; } }
    fn peek(&mut self) -> Result<char, String> { self.ws(); self.chars.get(self.i).copied().ok_or("unexpected end".into()) }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek()? {
            '{' => { self.i += 1; let mut pairs = Vec::new();
                if self.peek()? == '}' { self.i += 1; return Ok(Value::Obj(pairs)); }
                loop { let k = match self.value()? { Value::Str(s) => s, _ => return Err("object key".into()) };
                    if self.peek()? != ':' { return Err("expected :".into()); } self.i += 1;
                    let v = self.value()?; pairs.push((k, v));
                    match self.peek()? { ',' => self.i += 1, '}' => { self.i += 1; break; } _ => return Err("expected , or }".into()) } }
                Ok(Value::Obj(pairs)) }
            '[' => { self.i += 1; let mut items = Vec::new();
                if self.peek()? == ']' { self.i += 1; return Ok(Value::Arr(items)); }
                loop { items.push(self.value()?);
                    match self.peek()? { ',' => self.i += 1, ']' => { self.i += 1; break; } _ => return Err("expected , or ]".into()) } }
                Ok(Value::Arr(items)) }
            '"' => Ok(Value::Str(self.string()?)),
            't' => self.lit("true", Value::Bool(true)),
            'f' => self.lit("false", Value::Bool(false)),
            'n' => self.lit("null", Value::Null),
            _ => self.number(),
        }
    }
    fn lit(&mut self, word: &str, v: Value) -> Result<Value, String> {
        for c in word.chars() { if self.chars.get(self.i) != Some(&c) { return Err("bad literal".into()); } self.i += 1; }
        Ok(v)
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; let mut out = String::new();
        loop { let c = *self.chars.get(self.i).ok_or("unterminated string")?; self.i += 1;
            match c { '"' => break,
                '\\' => { let e = *self.chars.get(self.i).ok_or("bad escape")?; self.i += 1;
                    match e { '"' => out.push('"'), '\\' => out.push('\\'), '/' => out.push('/'),
                        'n' => out.push('\n'), 'r' => out.push('\r'), 't' => out.push('\t'),
                        'b' => out.push('\u{8}'), 'f' => out.push('\u{c}'),
                        'u' => { let hex: String = self.chars[self.i..self.i + 4].iter().collect();
                            self.i += 4;
                            let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u")?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}')); }
                        _ => return Err("bad escape".into()) } }
                c => out.push(c) } }
        Ok(out)
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        while self.i < self.chars.len() && "-+0123456789.eE".contains(self.chars[self.i]) { self.i += 1; }
        let text: String = self.chars[start..self.i].iter().collect();
        text.parse::<f64>().map(Value::Num).map_err(|_| "bad number".to_string())
    }
}
pub fn parse(text: &str) -> Result<Value, String> {
    let mut p = P { chars: text.chars().collect(), i: 0 };
    let v = p.value()?; p.ws();
    if p.i != p.chars.len() { return Err("trailing data".into()); }
    Ok(v)
}
