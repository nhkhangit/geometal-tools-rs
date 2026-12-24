#![doc = include_str!("README.md")]

use crate::{Error, Result};
use http::{HeaderMap, HeaderName, HeaderValue, Method, Request, StatusCode, header};
use url::Url;

fn add_header(headers: &mut HeaderMap, line: &str) -> Result<()> {
    let (name, value) = line
        .split_once(':')
        .ok_or_else(|| Error::invalid("expected Name: value"))?;
    let key = HeaderName::from_bytes(name.trim().as_bytes())
        .map_err(|_| Error::invalid("invalid header name"))?;
    if matches!(
        key,
        header::HOST | header::CONTENT_LENGTH | header::TRANSFER_ENCODING
    ) {
        return Err(Error::invalid(
            "leave routing and framing headers to the transport",
        ));
    }
    let mut value =
        HeaderValue::from_str(value.trim()).map_err(|_| Error::invalid("invalid header value"))?;
    if matches!(
        key,
        header::AUTHORIZATION | header::COOKIE | header::PROXY_AUTHORIZATION
    ) || key.as_str() == "x-api-key"
    {
        value.set_sensitive(true);
    }
    headers
        .try_append(key, value)
        .map_err(|_| Error::invalid("too many headers"))?;
    Ok(())
}

fn split_flag(token: &str) -> (&str, Option<&str>) {
    if token.starts_with("--")
        && let Some((key, value)) = token.split_once('=')
    {
        return (key, Some(value));
    }
    if token.len() > 2
        && ["-X", "-H", "-d"]
            .iter()
            .any(|flag| token.starts_with(flag))
    {
        return (&token[..2], Some(&token[2..]));
    }
    (token, None)
}

/// Interpret a single cURL request as data. No files, shell commands or network IO.
pub fn parse(command: &str) -> Result<Request<Vec<u8>>> {
    if command.len() > 1_000_000 {
        return Err(Error::invalid("request exceeds 1 MB"));
    }
    let tokens = shlex::split(command).ok_or_else(|| Error::invalid("unclosed cURL quote"))?;
    let mut args = tokens.iter().map(String::as_str);
    if !matches!(args.next(), Some("curl" | "curl.exe")) {
        return Err(Error::invalid("expected curl at the start"));
    }
    let mut target = None;
    let mut method = None;
    let mut headers = HeaderMap::new();
    let mut body = None;
    let mut json = false;
    while let Some(token) = args.next() {
        let (flag, inline) = split_flag(token);
        let mut take = || {
            inline
                .or_else(|| args.next())
                .ok_or_else(|| Error::invalid("missing cURL argument"))
        };
        match flag {
            "-X" | "--request" => {
                method = Some(
                    Method::from_bytes(take()?.as_bytes())
                        .map_err(|_| Error::invalid("invalid method"))?,
                );
            }
            "-H" | "--header" => add_header(&mut headers, take()?)?,
            "-d" | "--data" | "--data-raw" | "--data-binary" | "--json" => {
                let value = take()?;
                if body.is_some() || (flag != "--data-raw" && value.starts_with('@')) {
                    return Err(Error::invalid("supply a single inline request body"));
                }
                body = Some(value.as_bytes().to_vec());
                json = flag == "--json";
            }
            "--url" => {
                if target.replace(take()?).is_some() {
                    return Err(Error::invalid("expected one request URL"));
                }
            }
            "-s" | "-S" | "-sS" | "--silent" | "--show-error" | "-i" if inline.is_none() => {}
            _ if !token.starts_with('-') && target.is_none() => target = Some(token),
            _ => return Err(Error::invalid("unsupported cURL option or extra URL")),
        }
    }
    let mut url = Url::parse(target.ok_or_else(|| Error::invalid("missing URL"))?)
        .map_err(|_| Error::invalid("invalid URL"))?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(Error::invalid(
            "expected an HTTP(S) URL without embedded credentials",
        ));
    }
    url.set_fragment(None);
    let default_method = if body.is_some() {
        // Explicit headers override defaults even when they follow the body.
        let media_type = if json {
            headers
                .try_entry(header::ACCEPT)
                .map_err(|_| Error::invalid("too many headers"))?
                .or_insert(HeaderValue::from_static("application/json"));
            "application/json"
        } else {
            "application/x-www-form-urlencoded"
        };
        headers
            .try_entry(header::CONTENT_TYPE)
            .map_err(|_| Error::invalid("too many headers"))?
            .or_insert(HeaderValue::from_static(media_type));
        Method::POST
    } else {
        Method::GET
    };
    let mut request = Request::builder()
        .uri(url.as_str())
        .method(method.unwrap_or(default_method))
        .body(body.unwrap_or_default())
        .map_err(|_| Error::invalid("invalid request"))?;
    *request.headers_mut() = headers;
    Ok(request)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Step {
    pub index: usize,
    pub expected: StatusCode,
    pub actual: StatusCode,
}

/// Parse the entire script before dispatch. Stop on the first status mismatch.
pub fn replay(
    cases: &[(&str, u16)],
    mut send: impl FnMut(Request<Vec<u8>>) -> Result<StatusCode>,
) -> Result<Vec<Step>> {
    let requests = cases
        .iter()
        .map(|(command, status)| {
            let expected =
                StatusCode::from_u16(*status).map_err(|_| Error::invalid("invalid HTTP status"))?;
            Ok((parse(command)?, expected))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut history = Vec::new();
    for (index, (request, expected)) in requests.into_iter().enumerate() {
        let actual = send(request)?;
        history.push(Step {
            index,
            expected,
            actual,
        });
        if expected != actual {
            break;
        }
    }
    Ok(history)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_inline_flags_and_marks_auth_sensitive() {
        let r = parse("curl -sS -XPUT --url=https://api.example/1#section -H'Authorization: Bearer example' --json '{\"id\":1}'").unwrap();
        assert_eq!(r.method(), Method::PUT);
        assert_eq!(r.uri().path(), "/1");
        assert!(r.headers()[header::AUTHORIZATION].is_sensitive());
        assert_eq!(r.body(), br#"{"id":1}"#);
    }

    #[test]
    fn custom_headers_override_json_defaults_in_either_order() {
        let fields = "-H 'Accept: text/plain' -H 'Content-Type: application/problem+json'";
        for args in [
            format!("--json '{{}}' {fields}"),
            format!("{fields} --json '{{}}'"),
        ] {
            let request = parse(&format!("curl https://shop.example {args}")).unwrap();
            assert_eq!(request.headers().len(), 2);
            assert_eq!(request.headers()[header::ACCEPT], "text/plain");
            assert_eq!(
                request.headers()[header::CONTENT_TYPE],
                "application/problem+json"
            );
        }
    }

    #[test]
    fn malformed_tail_stops_the_whole_plan_before_dispatch() {
        let script = [
            ("curl https://shop.example", 200),
            ("curl -d @file https://shop.example", 201),
        ];
        let mut calls = 0;
        assert!(
            replay(&script, |_| {
                calls += 1;
                Ok(StatusCode::OK)
            })
            .is_err()
        );
        assert_eq!(calls, 0);
        for bad in [
            "curl 'missing",
            "curl https://a.example https://b.example",
            "curl file:///test",
            "curl -L https://x.example",
        ] {
            assert!(parse(bad).is_err());
        }
    }
}
