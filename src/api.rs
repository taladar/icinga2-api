//! Icinga API

pub mod action;
pub mod query;

#[cfg(feature = "async")]
pub mod async_client;
#[cfg(feature = "blocking")]
pub mod blocking;

/// a function that supplies additional headers for a request
#[cfg(any(feature = "async", feature = "blocking"))]
#[derive(Clone)]
struct RequestHeaders(std::sync::Arc<dyn Fn() -> reqwest::header::HeaderMap + Send + Sync>);

#[cfg(any(feature = "async", feature = "blocking"))]
impl std::fmt::Debug for RequestHeaders {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestHeaders").finish_non_exhaustive()
    }
}

#[cfg(test)]
#[cfg(all(feature = "async", feature = "blocking"))]
mod request_headers_test {
    //! tests for the additional request headers against a local socket, no
    //! Icinga needed
    use super::async_client::Icinga2Async;
    use super::blocking::Icinga2;
    use super::query::monitoring_objects::user_group::ListUserGroups;
    use crate::config::Icinga2Auth;
    use crate::types::monitoring_objects::user_group::IcingaUserGroup;
    use crate::types::query::{QueryResultObject, ResultsWrapper};
    use pretty_assertions::assert_eq;
    use std::error::Error;
    use std::io::{BufRead as _, BufReader, Write as _};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread::JoinHandle;

    /// the `x-test` headers of the requests received
    type Received = JoinHandle<Result<Vec<String>, std::io::Error>>;

    /// the response type of the query used here
    type UserGroups = ResultsWrapper<QueryResultObject<IcingaUserGroup>>;

    /// answer some requests with 204 and collect their `x-test` headers
    fn server(requests: usize) -> Result<(String, Received), Box<dyn Error>> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let url = format!("http://{}", listener.local_addr()?);
        let received = std::thread::spawn(move || {
            let mut values = Vec::new();
            for _ in 0..requests {
                let (mut stream, _) = listener.accept()?;
                for line in BufReader::new(stream.try_clone()?).lines() {
                    let line = line?;
                    if line.is_empty() {
                        break;
                    }
                    if let Some(value) = line.strip_prefix("x-test: ") {
                        values.push(value.to_owned());
                    }
                }
                stream.write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")?;
            }
            Ok(values)
        });
        Ok((url, received))
    }

    /// a function that supplies a header with a different value for each call
    fn counting_headers() -> impl Fn() -> reqwest::header::HeaderMap + Send + Sync + 'static {
        let calls = AtomicU64::new(0);
        move || {
            let call = calls.fetch_add(1, Ordering::Relaxed);
            std::iter::once((
                reqwest::header::HeaderName::from_static("x-test"),
                reqwest::header::HeaderValue::from(call),
            ))
            .collect()
        }
    }

    /// some credentials
    fn auth() -> Icinga2Auth {
        Icinga2Auth::Basic {
            username: "user".to_owned(),
            password: "password".to_owned(),
        }
    }

    #[test]
    fn supplied_for_each_request() -> Result<(), Box<dyn Error>> {
        let (url, received) = server(2)?;
        let mut icinga2 = Icinga2::from_parts(&url, None, auth())?;
        icinga2.set_request_headers(counting_headers());
        for _ in 0..2 {
            // the empty response is an error, only the request matters here
            let _ignored: Result<UserGroups, _> = icinga2.rest(ListUserGroups::builder().build()?);
        }
        let values = received.join().map_err(|_panic| "server panicked")??;
        assert_eq!(values, ["0", "1"]);
        Ok(())
    }

    #[tokio::test]
    async fn supplied_for_async_requests_and_the_event_stream() -> Result<(), Box<dyn Error>> {
        let (url, received) = server(2)?;
        let mut icinga2 = Icinga2Async::from_parts(&url, None, auth())?;
        icinga2.set_request_headers(counting_headers());
        let _ignored: Result<UserGroups, _> =
            icinga2.rest(ListUserGroups::builder().build()?).await;
        let _stream = icinga2.event_stream(&[], "test", None).await?;
        let values = received.join().map_err(|_panic| "server panicked")??;
        assert_eq!(values, ["0", "1"]);
        Ok(())
    }
}
