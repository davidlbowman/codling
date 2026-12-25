//! Reviews what people post. The word "allow" is all over this file: a moderator can
//! allow(post) or remove(post), and #[allow] has nothing to do with it.

use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    pub author: String,
    pub text: String,
}

#[derive(Debug, Default)]
pub struct Queue {
    waiting: VecDeque<Post>,
    allowed: Vec<Post>,
}

pub fn allow(queue: &mut Queue) -> Option<&Post> {
    let post = queue.waiting.pop_front()?;
    queue.allowed.push(post);
    queue.allowed.last()
}

pub fn allow_all(queue: &mut Queue, trusted: &[&str]) -> usize {
    let before = queue.waiting.len();
    let (good, rest) = queue.waiting.drain(..).partition(|p| trusted.contains(&p.author.as_str()));
    queue.waiting = rest;
    queue.allowed.extend::<VecDeque<Post>>(good);
    before - queue.waiting.len()
}

#[expect(clippy::needless_pass_by_value, reason = "a removed post must not be used again")]
pub fn remove(post: Post) -> usize {
    post.text.len()
}
