// needs: reqwest, tokio, serde_json
mod net {
    pub use reqwest::*;
    pub type Web = Client;
}

pub mod webhooks {
    use super::net::{self, Web, header::CONTENT_TYPE};
    use serde_json::{Value, json};
    use tokio::task::JoinSet;

    pub fn payload(event: &str, order: u64) -> Value {
        json!({ "event": event, "order": order })
    }

    pub async fn notify_all(web: &Web, hooks: Vec<String>, payload: &Value) -> usize {
        let mut calls = JoinSet::new();
        for hook in hooks {
            let request = web.post(hook).header(CONTENT_TYPE, "application/json"); //?
            let request = request.body(payload.to_string()); //?
            calls.spawn(async move { request.send().await.map(|answer| answer.status()) }); //~
        }
        let answers = calls.join_all().await;
        answers.into_iter().flatten().filter(net::StatusCode::is_success).count()
    }

    pub async fn ping(web: &Web, hook: net::Url) -> net::Result<net::Response> {
        let request = web.head(hook).build()?; //?
        web.execute(request).await //~
    }
}
