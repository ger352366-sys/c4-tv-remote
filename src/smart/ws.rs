#![allow(dead_code)]
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::crypto::{base64_encode, sha1};
use crate::jni;

pub enum TransportStream {
    Plain(TcpStream),
    Tls(i64), // handle from Java SslBridge
}

impl TransportStream {
    pub fn connect_plain(host: &str, port: u16, timeout_ms: u64) -> Result<Self, String> {
        let addr: SocketAddr = format!("{}:{}", host, port)
            .parse()
            .map_err(|e| format!("Địa chỉ không hợp lệ: {}", e))?;
        let s = TcpStream::connect_timeout(&addr, Duration::from_millis(timeout_ms))
            .map_err(|e| format!("Lỗi kết nối {}:{}: {}", host, port, e))?;
        let _ = s.set_read_timeout(Some(Duration::from_millis(2500)));
        let _ = s.set_write_timeout(Some(Duration::from_millis(2500)));
        let _ = s.set_nodelay(true);
        Ok(Self::Plain(s))
    }

    pub fn connect_tls(host: &str, port: u16, timeout_ms: i32) -> Result<Self, String> {
        let h = jni::tls_connect(host, port as i32, timeout_ms);
        if h <= 0 {
            Err(format!("Lỗi TLS {}:{}", host, port))
        } else {
            Ok(Self::Tls(h))
        }
    }

    pub fn set_read_timeout_ms(&self, ms: u64) {
        match self {
            Self::Plain(s) => {
                let _ = s.set_read_timeout(Some(Duration::from_millis(ms)));
            }
            Self::Tls(h) => jni::tls_set_timeout(*h, ms as i32),
        }
    }

    pub fn write_all(&mut self, data: &[u8]) -> Result<(), String> {
        match self {
            Self::Plain(s) => s.write_all(data).map_err(|e| e.to_string()),
            Self::Tls(h) => {
                if jni::tls_write(*h, data) {
                    Ok(())
                } else {
                    Err("TLS write failed".to_string())
                }
            }
        }
    }

    pub fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), String> {
        let mut off = 0;
        while off < buf.len() {
            let n = self.read(&mut buf[off..])?;
            if n == 0 {
                return Err("EOF".to_string());
            }
            off += n;
        }
        Ok(())
    }

    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, String> {
        match self {
            Self::Plain(s) => s.read(buf).map_err(|e| e.to_string()),
            Self::Tls(h) => {
                let n = jni::tls_read(*h, buf);
                if n < 0 {
                    Err("TLS read failed or timeout".to_string())
                } else {
                    Ok(n as usize)
                }
            }
        }
    }

    pub fn close(&mut self) {
        if let Self::Tls(h) = self {
            if *h > 0 {
                jni::tls_close(*h);
                *h = 0;
            }
        }
    }
}

impl Drop for TransportStream {
    fn drop(&mut self) {
        self.close();
    }
}

#[derive(Clone, Debug)]
pub enum WsFrame {
    Text(String),
    Binary(Vec<u8>),
    Ping(Vec<u8>),
    Pong(Vec<u8>),
    Close,
}

pub struct WsClient {
    stream: TransportStream,
    rng_state: u64,
}

impl WsClient {
    pub fn connect(
        host: &str,
        port: u16,
        path: &str,
        use_tls: bool,
        timeout_ms: u64,
    ) -> Result<Self, String> {
        let mut stream = if use_tls {
            TransportStream::connect_tls(host, port, timeout_ms as i32)?
        } else {
            TransportStream::connect_plain(host, port, timeout_ms)?
        };

        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xCAFEBABE12345678);
        let mut nonce = [0u8; 16];
        let mut x = seed ^ 0x9E3779B97F4A7C15;
        for b in &mut nonce {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = (x & 0xFF) as u8;
        }
        let sec_key = base64_encode(&nonce);
        let expected_accept = base64_encode(&sha1(
            format!("{}258EAFA5-E914-47DA-95CA-C5AB0DC85B11", sec_key).as_bytes(),
        ));

        let req = format!(
            "GET {} HTTP/1.1\r\nHost: {}:{}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {}\r\nSec-WebSocket-Version: 13\r\nOrigin: http://{}:{}\r\n\r\n",
            path, host, port, sec_key, host, port
        );
        stream.write_all(req.as_bytes())?;

        // Read HTTP response headers up to \r\n\r\n
        let mut hdr = Vec::with_capacity(1024);
        let mut byte = [0u8; 1];
        while hdr.len() < 8192 {
            stream.read_exact(&mut byte)?;
            hdr.push(byte[0]);
            if hdr.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        let hdr_str = String::from_utf8_lossy(&hdr);
        if !hdr_str.contains("101") {
            return Err(format!("WebSocket từ chối: {}", hdr_str.lines().next().unwrap_or("")));
        }
        if !hdr_str.to_ascii_lowercase().contains(&expected_accept.to_ascii_lowercase())
            && !hdr_str.to_ascii_lowercase().contains("sec-websocket-accept")
        {
            return Err("Sec-WebSocket-Accept không khớp".to_string());
        }

        stream.set_read_timeout_ms(200);
        Ok(Self { stream, rng_state: x })
    }

    fn next_mask(&mut self) -> [u8; 4] {
        self.rng_state ^= self.rng_state << 13;
        self.rng_state ^= self.rng_state >> 7;
        self.rng_state ^= self.rng_state << 17;
        (self.rng_state as u32).to_be_bytes()
    }

    pub fn send_frame(&mut self, opcode: u8, payload: &[u8]) -> Result<(), String> {
        let mut frame = Vec::with_capacity(14 + payload.len());
        frame.push(0x80 | (opcode & 0x0F));
        let len = payload.len();
        if len < 126 {
            frame.push(0x80 | (len as u8));
        } else if len <= 65535 {
            frame.push(0x80 | 126);
            frame.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            frame.push(0x80 | 127);
            frame.extend_from_slice(&(len as u64).to_be_bytes());
        }
        let mask = self.next_mask();
        frame.extend_from_slice(&mask);
        for (i, &b) in payload.iter().enumerate() {
            frame.push(b ^ mask[i & 3]);
        }
        self.stream.write_all(&frame)
    }

    pub fn send_text(&mut self, text: &str) -> Result<(), String> {
        self.send_frame(0x1, text.as_bytes())
    }

    pub fn send_pong(&mut self, data: &[u8]) -> Result<(), String> {
        self.send_frame(0xA, data)
    }

    pub fn set_read_timeout_ms(&self, ms: u64) {
        self.stream.set_read_timeout_ms(ms);
    }

    pub fn recv_frame(&mut self) -> Result<WsFrame, String> {
        let mut h = [0u8; 2];
        self.stream.read_exact(&mut h)?;
        let opcode = h[0] & 0x0F;
        let masked = (h[1] & 0x80) != 0;
        let mut len = (h[1] & 0x7F) as usize;
        if len == 126 {
            let mut ext = [0u8; 2];
            self.stream.read_exact(&mut ext)?;
            len = u16::from_be_bytes(ext) as usize;
        } else if len == 127 {
            let mut ext = [0u8; 8];
            self.stream.read_exact(&mut ext)?;
            len = u64::from_be_bytes(ext) as usize;
        }
        if len > 2 * 1024 * 1024 {
            return Err("Frame quá lớn".to_string());
        }
        let mut mask = [0u8; 4];
        if masked {
            self.stream.read_exact(&mut mask)?;
        }
        let mut payload = vec![0u8; len];
        if len > 0 {
            self.stream.read_exact(&mut payload)?;
            if masked {
                for (i, b) in payload.iter_mut().enumerate() {
                    *b ^= mask[i & 3];
                }
            }
        }
        match opcode {
            0x1 => Ok(WsFrame::Text(String::from_utf8_lossy(&payload).to_string())),
            0x2 => Ok(WsFrame::Binary(payload)),
            0x8 => Ok(WsFrame::Close),
            0x9 => Ok(WsFrame::Ping(payload)),
            0xA => Ok(WsFrame::Pong(payload)),
            _ => Ok(WsFrame::Binary(payload)),
        }
    }
}

/// Minimal synchronous HTTP/1.1 request helper (plain TCP or TLS)
pub fn http_request(
    host: &str,
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &[u8],
    use_tls: bool,
    timeout_ms: u64,
) -> Result<(u16, String), String> {
    let mut stream = if use_tls {
        TransportStream::connect_tls(host, port, timeout_ms as i32)?
    } else {
        TransportStream::connect_plain(host, port, timeout_ms)?
    };
    stream.set_read_timeout_ms(timeout_ms);

    let mut req = format!(
        "{} {} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\nContent-Length: {}\r\n",
        method, path, host, port, body.len()
    );
    for (k, v) in headers {
        req.push_str(&format!("{}: {}\r\n", k, v));
    }
    req.push_str("\r\n");

    stream.write_all(req.as_bytes())?;
    if !body.is_empty() {
        stream.write_all(body)?;
    }

    let mut raw = Vec::with_capacity(4096);
    let mut chunk = [0u8; 2048];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&chunk[..n]);
                if raw.len() > 256 * 1024 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&raw).to_string();
    let status = text
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let body_str = text
        .split_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .unwrap_or(text);
    Ok((status, body_str))
}
