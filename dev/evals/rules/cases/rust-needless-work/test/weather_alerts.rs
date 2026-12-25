#[derive(Clone, Copy, PartialEq)]
pub enum Severity {
    Low,
    High,
}

pub struct Alert {
    pub region: String,
    pub severity: Severity,
    pub history: Vec<f32>,
}

fn forecast(history: &[f32]) -> f32 {
    history.iter().rev().take(24).sum::<f32>() / 24.0
}

pub fn text(alert: &Alert) -> Option<String> {
    let expected = forecast(&alert.history); //~
    match alert.severity {
        Severity::Low => None,
        Severity::High => Some(format!("{}: {expected:.1} mm", alert.region)),
    }
}

pub fn dangerous(alert: &Alert) -> bool {
    (alert.severity == Severity::High) & (forecast(&alert.history) > 50.0) //~
}

pub fn loudest(alerts: &[Alert]) -> Option<&Alert> {
    alerts.iter().max_by(|a, b| forecast(&a.history).total_cmp(&forecast(&b.history)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet() {
        let alert = Alert { region: "Gent".into(), severity: Severity::Low, history: vec![] };
        let shown = text(&alert).unwrap_or(forecast(&[1.0]).to_string());
        assert!(!shown.is_empty());
    }
}
