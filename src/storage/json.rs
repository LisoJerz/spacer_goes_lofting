pub fn escape_string(s: &str) -> String {
	let mut out = String::with_capacity(s.len());
	for ch in s.chars() {
		match ch {
			'\\' => out.push_str("\\\\"),
			'"' => out.push_str("\\\""),
			'\n' => out.push_str("\\n"),
			'\r' => out.push_str("\\r"),
			'\t' => out.push_str("\\t"),
			c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
			_ => out.push(ch),
		}
	}
	out
}

pub struct JsonReader<'a> {
	src: &'a str,
	pos: usize,
}

impl<'a> JsonReader<'a> {
	pub fn new(src: &'a str) -> Self {
		Self { src, pos: 0 }
	}

	fn rest(&self) -> &'a str {
		&self.src[self.pos..]
	}

	fn peek(&self) -> Option<char> {
		self.rest().chars().next()
	}

	fn next_char(&mut self) -> Option<char> {
		let ch = self.peek()?;
		self.pos += ch.len_utf8();
		Some(ch)
	}

	fn skip_ws(&mut self) {
		while let Some(ch) = self.peek() {
			if ch.is_ascii_whitespace() {
				self.next_char();
			} else {
				break;
			}
		}
	}

	pub fn expect_eof(&mut self) -> Result<(), String> {
		self.skip_ws();
		match self.peek() {
			None => Ok(()),
			Some(ch) => Err(format!("Unexpected trailing character after JSON document: '{ch}'")),
		}
	}

	fn expect(&mut self, expected: char) -> Result<(), String> {
		self.skip_ws();
		match self.next_char() {
			Some(ch) if ch == expected => Ok(()),
			other => Err(format!("Expected '{expected}', got {other:?}")),
		}
	}

	pub fn parse_string(&mut self) -> Result<String, String> {
		self.expect('"')?;
		let mut out = String::new();
		while let Some(ch) = self.next_char() {
			match ch {
				'"' => return Ok(out),
				'\\' => match self.next_char() {
					Some('\\') => out.push('\\'),
					Some('"') => out.push('"'),
					Some('n') => out.push('\n'),
					Some('r') => out.push('\r'),
					Some('t') => out.push('\t'),
					Some('/') => out.push('/'),
					Some('b') => out.push('\u{0008}'),
					Some('f') => out.push('\u{000C}'),
					other => {
						return Err(format!("Unsupported escape sequence: \\{other:?}"));
					}
				},
				_ => out.push(ch),
			}
		}
		Err("Unterminated string in JSON".to_owned())
	}

	pub fn parse_nullable_string(&mut self) -> Result<Option<String>, String> {
		self.skip_ws();
		if let Some(after) = self.rest().strip_prefix("null")
			&& after
				.chars()
				.next()
				.is_none_or(|c| c.is_ascii_whitespace() || matches!(c, ',' | '}' | ']'))
		{
			self.pos += 4;
			return Ok(None);
		}
		self.parse_string().map(Some)
	}

	pub fn parse_f32(&mut self) -> Result<f32, String> {
		self.skip_ws();
		let start = self.pos;
		while let Some(ch) = self.peek() {
			if ch.is_ascii_digit() || matches!(ch, '+' | '-' | '.' | 'e' | 'E') {
				self.next_char();
			} else {
				break;
			}
		}
		let slice = &self.src[start..self.pos];
		slice
			.parse::<f32>()
			.map_err(|_| format!("Invalid number: '{slice}'"))
	}

	pub fn parse_f32_pair(&mut self) -> Result<[f32; 2], String> {
		self.expect('[')?;
		let x = self.parse_f32()?;
		self.expect(',')?;
		let y = self.parse_f32()?;
		self.expect(']')?;
		Ok([x, y])
	}

	pub fn parse_i32(&mut self) -> Result<i32, String> {
		self.skip_ws();
		let start = self.pos;
		if matches!(self.peek(), Some('+' | '-')) {
			self.next_char();
		}
		while let Some(ch) = self.peek() {
			if ch.is_ascii_digit() {
				self.next_char();
			} else {
				break;
			}
		}
		let slice = &self.src[start..self.pos];
		slice
			.parse::<i32>()
			.map_err(|_| format!("Invalid integer: '{slice}'"))
	}

	pub fn parse_i32_pair(&mut self) -> Result<[i32; 2], String> {
		self.expect('[')?;
		let x = self.parse_i32()?;
		self.expect(',')?;
		let y = self.parse_i32()?;
		self.expect(']')?;
		Ok([x, y])
	}

	pub fn parse_object(
		&mut self,
		mut on_entry: impl FnMut(&str, &mut Self) -> Result<(), String>,
	) -> Result<(), String> {
		self.expect('{')?;
		self.skip_ws();
		if self.peek() == Some('}') {
			self.next_char();
			return Ok(());
		}
		loop {
			let key = self.parse_string()?;
			self.expect(':')?;
			on_entry(&key, self)?;
			self.skip_ws();
			match self.next_char() {
				Some(',') => {}
				Some('}') => return Ok(()),
				_ => return Err("Expected ',' or '}' in JSON object".to_owned()),
			}
		}
	}

	pub fn parse_array<T>(
		&mut self,
		mut on_element: impl FnMut(&mut Self) -> Result<T, String>,
	) -> Result<Vec<T>, String> {
		self.expect('[')?;
		let mut items = Vec::new();
		self.skip_ws();
		if self.peek() == Some(']') {
			self.next_char();
			return Ok(items);
		}
		loop {
			items.push(on_element(self)?);
			self.skip_ws();
			match self.next_char() {
				Some(',') => {}
				Some(']') => return Ok(items),
				_ => return Err("Expected ',' or ']' in JSON array".to_owned()),
			}
		}
	}

	pub fn skip_value(&mut self) -> Result<(), String> {
		self.skip_ws();
		match self.peek() {
			Some('"') => self.parse_string().map(|_| ()),
			Some('{') => self.parse_object(|_, r| r.skip_value()),
			Some('[') => self.parse_array(|r| r.skip_value()).map(|_| ()),
			Some(_) => {
				let start = self.pos;
				while let Some(ch) = self.peek() {
					if ch.is_ascii_whitespace() || matches!(ch, ',' | ']' | '}') {
						break;
					}
					self.next_char();
				}
				if self.pos == start {
					Err("Empty JSON value".to_owned())
				} else {
					Ok(())
				}
			}
			None => Err("Unexpected end of JSON input".to_owned()),
		}
	}
}
