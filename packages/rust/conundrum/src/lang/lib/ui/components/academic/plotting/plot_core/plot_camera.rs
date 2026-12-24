use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    lang::lib::ui::components::academic::plotting::plot_core::plot_data::PlotInput,
    parsers::conundrum::logic::object::object::ConundrumObject,
};

/// How far away Plotly's own default camera is, in lengths of the plot's box.
const DISTANCE: f64 = 1.25 * 1.732_050_807_568_877_2;
/// Closer than this to straight up or down, "up" can't be the z axis.
const NEARLY_VERTICAL: f64 = 0.5;

const NAMES: [&str; 7] = ["top", "bottom", "front", "back", "left", "right", "isometric"];

/// ## Plot camera
///
/// Where a 3D plot is seen from when it's first drawn. Readers can still turn it.
///
/// - `camera={[45, 30]}`: degrees around the z axis, counterclockwise from the x axis, then
///   degrees up from the floor. A third number is the zoom: 2 is twice as close.
/// - `camera="top"`: or `bottom`, `front`, `back`, `left`, `right`, `isometric`.
#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct PlotCamera {
    /// Degrees around the z axis from the x axis.
    pub azimuth: f64,
    /// Degrees above the floor, from -90 to 90.
    pub elevation: f64,
    pub zoom: f64,
}

impl PlotCamera {
    pub fn from_props(props: &ConundrumObject) -> Result<Option<PlotCamera>, String> {
        const HELP: &str = "Write `camera` as degrees around and degrees up, like camera={[45, 30]}, with a zoom if you like, camera={[45, 30, 1.5]}, or as a side, like camera=\"top\"";
        match PlotInput::from_props(props, "camera") {
            None => Ok(None),
            Some(Ok(PlotInput::Numbers(numbers))) => {
                let (azimuth, elevation, zoom) = match numbers.as_slice() {
                    [azimuth, elevation] => (*azimuth, *elevation, 1.0),
                    [azimuth, elevation, zoom] => (*azimuth, *elevation, *zoom),
                    _ => return Err(format!("{HELP}.")),
                };
                if ![azimuth, elevation, zoom].iter().all(|n| n.is_finite()) || zoom <= 0.0 || elevation.abs() > 90.0 {
                    return Err(format!("{HELP}. Degrees up go from -90 to 90, and the zoom is more than 0."));
                }
                Ok(Some(PlotCamera { azimuth, elevation, zoom }))
            }
            Some(Ok(PlotInput::Column(name))) => match PlotCamera::named(&name) {
                Some(camera) => Ok(Some(camera)),
                None => Err(format!("{HELP}. The sides are {}.", NAMES.join(", "))),
            },
            // What went wrong in the note's own code says more than how to write a camera.
            Some(Err(problem)) if !problem.starts_with("`camera`") => Err(problem),
            Some(_) => Err(format!("{HELP}.")),
        }
    }

    fn named(name: &str) -> Option<PlotCamera> {
        let (azimuth, elevation) = match name.trim().to_lowercase().as_str() {
            "top" => (-90.0, 90.0),
            "bottom" => (-90.0, -90.0),
            "front" => (-90.0, 0.0),
            "back" => (90.0, 0.0),
            "left" => (180.0, 0.0),
            "right" => (0.0, 0.0),
            // Looking along the diagonal of a cube.
            "isometric" => (45.0, 35.264),
            _ => return None,
        };
        Some(PlotCamera { azimuth, elevation, zoom: 1.0 })
    }

    /// Plotly's `scene.camera`.
    pub fn to_layout(&self) -> Value {
        let distance = DISTANCE / self.zoom;
        let (around, up) = (self.azimuth.to_radians(), self.elevation.to_radians());
        let vertical = 90.0 - self.elevation.abs() < NEARLY_VERTICAL;
        let floor = if vertical { 0.0 } else { distance * up.cos() };
        json!({
            "eye": { "x": floor * around.cos(), "y": floor * around.sin(), "z": distance * up.sin() },
            // Seen from straight above or below, z points at the reader, so y is up.
            "up": if vertical { json!({ "x": 0, "y": 1, "z": 0 }) } else { json!({ "x": 0, "y": 0, "z": 1 }) },
            "center": { "x": 0, "y": 0, "z": 0 },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        lang::elements::parsed_elements::ParsedElement,
        parsers::conundrum::logic::{string::conundrum_string::ConundrumString, token::ConundrumLogicToken},
    };

    fn eye(camera: PlotCamera) -> [f64; 3] {
        let layout = camera.to_layout();
        ["x", "y", "z"].map(|axis| layout["eye"][axis].as_f64().unwrap())
    }

    fn near(camera: PlotCamera, expected: [f64; 3]) {
        let eye = eye(camera);
        assert!(eye.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-3), "{eye:?} != {expected:?}");
    }

    fn from_text(text: &str) -> Result<Option<PlotCamera>, String> {
        let props = ConundrumObject::default();
        props.data.insert("camera".into(), ParsedElement::Logic(ConundrumLogicToken::String(ConundrumString(text.into()))));
        PlotCamera::from_props(&props)
    }

    #[test]
    fn angles_become_a_position() {
        near(PlotCamera { azimuth: 45.0, elevation: 30.0, zoom: 1.0 }, [1.3258, 1.3258, 1.0825]);
        near(PlotCamera { azimuth: 45.0, elevation: 30.0, zoom: 2.0 }, [0.6629, 0.6629, 0.5413]);
    }

    #[test]
    fn sides_have_names() {
        near(from_text("top").unwrap().unwrap(), [0.0, 0.0, 2.1651]);
        near(from_text("Front").unwrap().unwrap(), [0.0, -2.1651, 0.0]);
        near(from_text("right").unwrap().unwrap(), [2.1651, 0.0, 0.0]);
        near(from_text("isometric").unwrap().unwrap(), [1.25, 1.25, 1.25]);
        assert_eq!(from_text("top").unwrap().unwrap().to_layout()["up"], json!({ "x": 0, "y": 1, "z": 0 }));
        assert_eq!(from_text("front").unwrap().unwrap().to_layout()["up"], json!({ "x": 0, "y": 0, "z": 1 }));
        assert!(from_text("sideways").unwrap_err().contains("isometric"));
    }

    #[test]
    fn no_camera_is_plotlys_own() {
        assert_eq!(PlotCamera::from_props(&ConundrumObject::default()), Ok(None));
    }
}
