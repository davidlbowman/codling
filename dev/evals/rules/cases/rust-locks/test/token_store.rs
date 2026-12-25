use std::future::Future;
use std::pin::Pin;
use std::sync::RwLock;

type Reply = Pin<Box<dyn Future<Output = String> + Send>>;

pub struct TokenStore {
    token: RwLock<Option<String>>,
    renew: fn(Option<String>) -> Reply,
}

impl TokenStore {
    pub async fn token(&self) -> String {
        let old = {
            let token = self.token.read().unwrap();
            if let Some(token) = token.as_ref().filter(|token| !token.ends_with('!')) {
                return token.clone();
            }
            token.clone()
        };
        let fresh = (self.renew)(old).await;
        *self.token.write().unwrap() = Some(fresh.clone());
        fresh
    }

    pub async fn replace(&self) {
        *self.token.write().unwrap() = None;
        let renewed = (self.renew)(None);
        let text = renewed.await;
        self.token.write().unwrap().replace(text);
    }
}
