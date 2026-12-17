//! Local vector provider badges. Identification is visual only: never changes server configuration.
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Provider { Gmail, Yahoo, Tim, Icloud }

impl Provider {
    pub(crate) fn from_email(email: &str) -> Option<Self> {
        let (_, domain) = email.trim().rsplit_once('@')?;
        match domain.to_ascii_lowercase().as_str() {
            "gmail.com" | "googlemail.com" => Some(Self::Gmail),
            "yahoo.com" | "yahoo.it" | "yahoo.co.uk" | "yahoo.fr" | "yahoo.de" | "ymail.com" | "rocketmail.com" => Some(Self::Yahoo),
            "tim.it" | "alice.it" | "tin.it" => Some(Self::Tim),
            "icloud.com" | "me.com" | "mac.com" => Some(Self::Icloud),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self { Self::Gmail => "Gmail", Self::Yahoo => "Yahoo", Self::Tim => "TIM", Self::Icloud => "iCloud" }
    }
}

/// Draw the circular badge at any DPI, without a network request or an icon font.
pub(crate) fn paint(p: &Painter, rect: Rect, provider: Provider) {
    let d = rect.width().min(rect.height());
    let origin = rect.center() - Vec2::splat(d / 2.0);
    let at = |x: f32, y: f32| origin + Vec2::new(x, y) * (d / 64.0);
    let rgb = Color32::from_rgb;
    let color = match provider { Provider::Tim => rgb(0, 51, 153), _ => Color32::WHITE };
    p.circle_filled(rect.center(), d / 2.0, color);
    p.circle_stroke(rect.center(), d / 2.0 - 0.4, Stroke::new(0.7, rgb(220, 220, 226)));
    let line = |pts: &[(f32, f32)], c: Color32, width: f32| {
        let vertices: Vec<Pos2> = pts.iter().map(|&(x,y)| at(x,y)).collect();
        p.add(Shape::line(vertices, Stroke::new(width*d/64.0,c)));
    };
    let rounded = |x: f32, y: f32, w: f32, h: f32, c: Color32| {
        p.rect_filled(Rect::from_min_max(at(x,y),at(x+w,y+h)), (h*d/128.0).min(2.0), c);
    };
    match provider {
        Provider::Gmail => {
            line(&[(14.0, 45.0), (14.0, 20.0)], rgb(66,133,244), 7.0);
            line(&[(50.0, 45.0), (50.0, 20.0)], rgb(52,168,83), 7.0);
            line(&[(14.0,20.0),(32.0,34.0),(50.0,20.0)], rgb(234,67,53), 7.0);
            line(&[(46.0,23.0),(50.0,20.0),(50.0,29.0)], rgb(251,188,4), 7.0);
        }
        Provider::Yahoo => {
            let purple = rgb(96,1,210);
            p.add(Shape::convex_polygon(vec![at(28.0,12.0),at(41.0,15.0),at(32.0,39.0),at(23.0,37.0)],purple,Stroke::NONE));
            p.circle_filled(at(26.5,47.0),6.2*d/64.0,purple);
        }
        Provider::Tim => {
            let red = rgb(230,0,45);
            rounded(12.0,17.0,40.0,8.0,red);
            for y in [28.0,39.0] {
                rounded(12.0,y,15.5,8.0,red);
                rounded(36.5,y,15.5,8.0,red);
            }
        }
        Provider::Icloud => {
            let blue = rgb(72,159,241);
            // Deliberately leave a generous white inset around the cloud.
            for (x,y,r) in [(23.0,34.0,7.0),(31.0,27.0,10.0),(41.0,33.0,8.0)] {
                p.circle_filled(at(x,y),r*d/64.0,blue);
            }
            rounded(23.0,34.0,18.0,8.0,blue);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recognized_domains_only() {
        assert_eq!(Provider::from_email("User@GMAIL.COM"), Some(Provider::Gmail));
        assert_eq!(Provider::from_email("user@yahoo.it"), Some(Provider::Yahoo));
        assert_eq!(Provider::from_email("user@alice.it"), Some(Provider::Tim));
        assert_eq!(Provider::from_email("user@icloud.com"), Some(Provider::Icloud));
        for untouched in ["libero.it","virgilio.it","infomaniak.com","hotmail.com","outlook.com","fakegmail.com"] {
            assert_eq!(Provider::from_email(&format!("user@{untouched}")),None);
        }
        assert_eq!(Provider::from_email("gmail.com"), None);
    }
}
