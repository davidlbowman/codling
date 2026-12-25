// needs: lettre
use lettre::message::header::ContentType;
use lettre::{Message, SmtpTransport, Transport};
use std::error::Error;

pub struct Order {
    pub number: u32,
    pub email: String,
    pub cents: u64,
}

pub fn receipt(order: &Order) -> Result<Message, Box<dyn Error>> {
    let body = format!("You paid {}.{:02}.", order.cents / 100, order.cents % 100);
    Ok(Message::builder()
        .from("shop@example.com".parse()?)
        .to(order.email.parse()?)
        .subject(format!("Receipt {}", order.number))
        .header(ContentType::TEXT_PLAIN)
        .body(body)?)
}

pub fn send(orders: &[Order]) -> Result<usize, Box<dyn Error>> {
    let mailer = SmtpTransport::builder_dangerous("mail.example.com").build(); //?
    let mut sent = 0;
    for order in orders {
        let message = receipt(order)?;
        if mailer.send(&message)?.is_positive() { //~
            sent += 1;
        }
    }
    Ok(sent)
}
