//! N-dimensional arrays as plot data: `z={array("heat-grid")}`.

use serde::{Deserialize, Serialize};

use crate::{
    ecosystem::arrays::nd_array::{NdArray, RealValues, shown_shape},
    lang::lib::ui::components::academic::plotting::plot_core::{
        plot_data::{PlotInput, grid_points},
        prop_reader::PlotRange,
    },
};

/// An array in a plot's property. Serialized as its shape and fingerprint, so the plot cache's keys
/// stay small.
#[typeshare::typeshare]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlotArray {
    #[serde(skip)]
    values: Option<NdArray>,
    pub shape: Vec<u32>,
    /// Changes whenever a value does.
    pub fingerprint: String,
}

impl PartialEq for PlotArray {
    fn eq(&self, other: &Self) -> bool {
        self.shape == other.shape && self.fingerprint == other.fingerprint
    }
}

impl std::fmt::Display for PlotArray {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} array", shown_shape(&self.lengths()))
    }
}

impl PlotArray {
    pub fn new(array: NdArray) -> PlotArray {
        PlotArray { shape: array.shape().iter().map(|side| *side as u32).collect(),
                    fingerprint: format!("{:016x}", array.fingerprint()),
                    values: Some(array) }
    }

    pub fn array(&self) -> Option<&NdArray> {
        self.values.as_ref()
    }

    fn lengths(&self) -> Vec<usize> {
        self.shape.iter().map(|side| *side as usize).collect()
    }

    /// The numbers, for the property `key`, which draws arrays with this many `dimensions`.
    pub fn numbers(&self, key: &str, dimensions: usize) -> Result<&RealValues, String> {
        let array = self.values.as_ref().ok_or_else(|| format!("`{key}` wasn't loaded."))?;
        let Ok(numbers) = array.real() else {
            return Err(format!("`{key}` holds complex numbers. Add `.real()` or `.abs()` after it to get ones that can be drawn."));
        };
        if array.is_empty() {
            return Err(format!("`{key}` is an empty array ({}), so there's nothing to draw.", shown_shape(array.shape())));
        }
        let needs = if dimensions == 1 { "one dimension".to_string() } else { format!("{dimensions} dimensions") };
        match array.shape().len() {
            n if n == dimensions => Ok(numbers),
            n if n > dimensions => Err(format!("`{key}` needs {needs}, but this is a {self}. Pick part of it by adding `{}` after it.",
                                               "[0]".repeat(n - dimensions))),
            _ => Err(format!("`{key}` needs {needs}, but this is a {self}. Give it more with `.reshape([{}])`.",
                             if dimensions == 2 { "rows, columns" } else { "x, y, z" })),
        }
    }
}

/// At most `most` places along `len` values, evenly spaced, with the first and the last.
pub fn steps(len: usize, most: usize) -> Vec<usize> {
    if len <= most {
        return (0..len).collect();
    }
    let gaps = most.max(2) - 1;
    (0..=gaps).map(|k| (k as f64 * (len - 1) as f64 / gaps as f64).round() as usize).collect()
}

/// Where `places` are, on an axis whose `length` values are spread over `range`.
pub fn spread(range: PlotRange, length: usize, places: &[usize]) -> Vec<f64> {
    let gaps = length.max(2) - 1;
    places.iter().map(|k| range.min + (range.max - range.min) * *k as f64 / gaps as f64).collect()
}

/// The length of each axis (x, y, then z) of the first array in `inputs` with this many dimensions.
/// In two dimensions the rows run along y.
pub fn axis_lengths<'a>(inputs: impl IntoIterator<Item = &'a PlotInput>, dimensions: usize) -> Option<Vec<usize>> {
    inputs.into_iter().find_map(|input| match input {
                          PlotInput::Array(array) if array.shape.len() == dimensions => {
                              let mut lengths = array.lengths();
                              if dimensions == 2 {
                                  lengths.reverse();
                              }
                              Some(lengths)
                          }
                          _ => None,
                      })
}

/// The grid that a plot's arrays give, when they're what says where its points are.
pub struct ArrayGrid {
    /// Of x, y, and z in 3D.
    lengths: Vec<usize>,
    /// What's drawn of each axis.
    places: Vec<Vec<usize>>,
}

impl ArrayGrid {
    /// `None` when no input is an array, or the plot has `positions`. Draws at most `most` steps
    /// along each axis.
    pub fn of(inputs: &[(&str, &PlotInput)],
              positions: &[PlotInput],
              dimensions: usize,
              most: u32)
              -> Result<Option<ArrayGrid>, String> {
        if !positions.is_empty() {
            return Ok(None);
        }
        let mut first: Option<(&str, &PlotArray)> = None;
        for (key, input) in inputs {
            let PlotInput::Array(array) = input else { continue };
            array.numbers(key, dimensions)?;
            let (first_key, known) = *first.get_or_insert((key, array));
            if known.shape != array.shape {
                return Err(format!("`{first_key}` is a {known}, but `{key}` is a {array}. They need the same shape."));
            }
        }
        Ok(first.and_then(|(_, array)| axis_lengths([&PlotInput::Array(array.clone())], dimensions))
                .map(|lengths| ArrayGrid { places: lengths.iter().map(|length| steps(*length, most as usize)).collect(),
                                           lengths }))
    }

    /// Every point's position, one list for each axis. The first axis changes fastest.
    pub fn positions(&self, ranges: &[PlotRange]) -> Vec<Vec<f64>> {
        let axes: Vec<Vec<f64>> = ranges.iter()
                                        .zip(&self.lengths)
                                        .zip(&self.places)
                                        .map(|((range, length), places)| spread(*range, *length, places))
                                        .collect();
        grid_points(&axes)
    }

    /// The number of points drawn along each axis.
    pub fn sides(&self) -> Vec<usize> {
        self.places.iter().map(Vec::len).collect()
    }

    /// An array's value at every point, in the order of [`ArrayGrid::positions`].
    pub fn numbers(&self, key: &str, array: &PlotArray) -> Result<Vec<f64>, String> {
        let numbers = array.numbers(key, self.places.len())?;
        Ok(match self.places.as_slice() {
               [xs, ys] => ys.iter().flat_map(|y| xs.iter().map(move |x| numbers[[*y, *x]])).collect(),
               [xs, ys, zs] => {
                   zs.iter()
                     .flat_map(|z| ys.iter().flat_map(move |y| xs.iter().map(move |x| numbers[[*x, *y, *z]])))
                     .collect()
               }
               _ => Vec::new(),
           })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::{
        ecosystem::arrays::{
            array_registry::{invalidate_array, test_support::with_arrays},
            npy::tests::made,
        },
        lang::runtime::{parse_conundrum_string::parse_elements, traits::html_js_component_result::HtmlJsComponentResult},
        parsers::conundrum::logic::object::object::ConundrumObject,
        testing::wrap_test_content::wrap_test_conundrum_content,
    };

    /// The note as HTML, with plain quotes.
    fn render(content: &str) -> String {
        let mut input = wrap_test_conundrum_content(content);
        {
            let mut state = input.state.write_arc();
            state.ui_params.asset_base_url = Some("fluster-asset://".to_string());
            state.logic.use_library(&state.ui_params);
        }
        let elements = parse_elements(&mut input).unwrap_or_else(|e| panic!("Parses {:?}: {:?}", content, e));
        elements.iter()
                .map(|e| e.to_html_js_component(Arc::clone(&input.state)).expect("Renders"))
                .collect::<String>()
                .replace("&quot;", "\"")
    }

    #[track_caller]
    fn shows(html: &str, parts: &[&str]) {
        assert!(!html.contains("cdrm-plot-error"), "{}", &html[..html.len().min(3000)]);
        for part in parts {
            assert!(html.contains(part), "{part} isn't in {}", &html[..html.len().min(3000)]);
        }
    }

    #[track_caller]
    fn fails(html: &str, parts: &[&str]) {
        assert!(html.contains("cdrm-plot-error"), "{}", &html[..html.len().min(3000)]);
        for part in parts {
            assert!(html.contains(part), "{part} isn't in {}", &html[..html.len().min(3000)]);
        }
    }

    /// The numbers in the first `"key":[…]`.
    fn numbers(html: &str, key: &str) -> Vec<f64> {
        let start = html.find(&format!("\"{key}\":[")).unwrap_or_else(|| panic!("no {key}")) + key.len() + 4;
        html[start..].split(']').next().unwrap().split(',').map(|n| n.parse().unwrap_or(f64::NAN)).collect()
    }

    fn counting(shape: &[usize]) -> Vec<u8> {
        made(shape, &(0..shape.iter().product::<usize>()).map(|n| n as f64).collect::<Vec<_>>())
    }

    #[test]
    fn steps_keep_both_ends() {
        assert_eq!(steps(3, 200), [0, 1, 2]);
        assert_eq!(steps(0, 200), [0usize; 0]);
        assert_eq!(steps(101, 5), [0, 25, 50, 75, 100]);
        let many = steps(1000, 200);
        assert_eq!((many.len(), many[0], many[199]), (200, 0, 999));
        assert!(many.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn a_list_of_numbers() {
        with_arrays(&[], |host| {
            host.put("t", made(&[3], &[1.0, 2.0, 4.0]));
            host.put("v", made(&[2, 3], &[5.0, 6.0, 7.0, 8.0, 9.0, 10.0]));
            shows(&render("<LinePlot x={array(\"t\")} y={array(\"v\")[1]} />\n"), &["\"x\":[1.0,2.0,4.0]", "\"y\":[8.0,9.0,10.0]"]);
            shows(&render("<LinePlot y={array(\"t\")} yError={array(\"t\")} />\n"), &["\"x\":[0.0,1.0,2.0]", "\"array\":[1.0,2.0,4.0]"]);
            shows(&render("<DistributionPlot x={array(\"t\")} />\n"), &["\"x\":[1.0,2.0,4.0]"]);
            shows(&render("<PolarPlot r={array(\"t\")} theta={array(\"t\")} />\n"), &["\"r\":[1.0,2.0,4.0]"]);
            shows(&render("<ScatterPlot3D x={array(\"t\")} y={array(\"t\")} z={array(\"v\")[0]} colorBy={array(\"t\")} />\n"),
                  &["\"z\":[5.0,6.0,7.0]", "\"color\":[1.0,2.0,4.0]"]);
        });
    }

    #[test]
    fn a_surface() {
        with_arrays(&[], |host| {
            host.put("grid", counting(&[2, 3]));
            shows(&render("<SurfacePlot z={array(\"grid\")} />\n"),
                  &["\"z\":[[0.0,1.0,2.0],[3.0,4.0,5.0]]", "\"x\":[0.0,1.0,2.0]", "\"y\":[0.0,1.0]"]);
            shows(&render("<SurfacePlot z={array(\"grid\")} xMin={0} xMax={1} yMin={4} />\n"), &["\"x\":[0.0,0.5,1.0]", "\"y\":[4.0,5.0]"]);
            shows(&render("<SurfacePlot z={array(\"grid\")} x={[5, 6, 7]} />\n"), &["\"x\":[5.0,6.0,7.0]"]);
        });
    }

    #[test]
    fn a_volume_in_x_y_z_order() {
        with_arrays(&["cube"], |_| {
            let html = render("<VolumePlot value={array(\"cube\")} />\n");
            shows(&html, &[]);
            let [x, y, z, value] = ["x", "y", "z", "value"].map(|key| numbers(&html, key));
            assert_eq!((x.len(), value.len()), (24, 24));
            for i in 0..24 {
                assert_eq!(value[i], x[i] * 12.0 + y[i] * 4.0 + z[i]);
            }
            assert!((0..24).any(|i| (x[i], y[i], z[i], value[i]) == (1.0, 2.0, 3.0, 23.0)));
            assert_eq!(numbers(&render("<VolumePlot value={array(\"cube\")} xMin={-1} xMax={1} />\n"), "x")[..2], [-1.0, 1.0]);
        });
    }

    #[test]
    fn quiver_and_vector_fields() {
        with_arrays(&["cube"], |host| {
            // Rows run along y: the arrow at x = 2, y = 1 is the last one.
            host.put("u", made(&[2, 3], &[0.0, 0.0, 0.0, 0.0, 0.0, 6.0]));
            let html = render("<QuiverPlot u={array(\"u\")} v={0} scale={0.5} />\n");
            shows(&html, &["\"x\":[2.0,5.0,null]", "\"y\":[1.0,1.0,null]"]);
            shows(&render("<QuiverPlot u={array(\"u\")} v={(x, y) => x} />\n"), &[]);
            let html = render("<VectorFieldPlot u={array(\"cube\") } v={0} w={0} scale={1} />\n");
            shows(&html, &["\"cone\"", "x: 1, y: 2, z: 3", "u: 23"]);
            host.put("other", counting(&[3, 2]));
            fails(&render("<QuiverPlot u={array(\"u\")} v={array(\"other\")} />\n"), &["2×3", "3×2"]);
        });
    }

    #[test]
    fn the_wrong_number_of_dimensions() {
        with_arrays(&["cube"], |host| {
            host.put("list", counting(&[4]));
            fails(&render("<SurfacePlot z={array(\"cube\")} />\n"), &["2×3×4", "`[0]`"]);
            fails(&render("<LinePlot y={array(\"cube\")} />\n"), &["2×3×4", "`[0][0]`"]);
            fails(&render("<SurfacePlot z={array(\"list\")} />\n"), &["4-value", "reshape"]);
            fails(&render("<VolumePlot value={array(\"list\")} />\n"), &["4-value", "reshape"]);
            fails(&render("<QuiverPlot u={array(\"cube\")} v={0} />\n"), &["2×3×4", "`[0]`"]);
            // Saved again with the right shape, it draws.
            host.put("cube", counting(&[2, 2]));
            invalidate_array("cube".to_string());
            shows(&render("<SurfacePlot z={array(\"cube\")} />\n"), &["[[0.0,1.0],[2.0,3.0]]"]);
        });
    }

    #[test]
    fn thins_large_arrays() {
        with_arrays(&[], |host| {
            host.put("wide", counting(&[1000, 1000]));
            let html = render("<SurfacePlot z={array(\"wide\")} />\n");
            shows(&html, &["\"z\":[[0.0,", ",999999.0]]"]);
            let x = numbers(&html, "x");
            assert_eq!((x.len(), x[0], x[199]), (200, 0.0, 999.0));

            host.put("deep", counting(&[100, 100, 100]));
            let html = render("<VolumePlot value={array(\"deep\")} />\n");
            let (x, value) = (numbers(&html, "x"), numbers(&html, "value"));
            assert_eq!((value.len(), value[0], value[63_999], x[39]), (64_000, 0.0, 999_999.0, 99.0));

            host.put("long", counting(&[200_000]));
            let html = render("<LinePlot x={array(\"long\")} y={array(\"long\")} />\n");
            let (x, y) = (numbers(&html, "x"), numbers(&html, "y"));
            assert_eq!((x.len(), y[49_999]), (50_000, 199_999.0));
            assert_eq!(x, y);
            assert_eq!(numbers(&render("<LinePlot y={array(\"long\")} />\n"), "x"), y);
            // Colors come from the same places, though `x` is a list.
            let html = render("<ScatterPlot y={array(\"long\")} colorBy={array(\"long\")} />\n");
            assert_eq!(numbers(&html, "color"), y);
            // Counting some of the values would give the wrong counts.
            assert_eq!(numbers(&render("<DistributionPlot x={array(\"long\")} />\n"), "x").len(), 200_000);
            host.put("longer", counting(&[200_001]));
            fails(&render("<DistributionPlot x={array(\"longer\")} />\n"), &["200,000"]);
        });
    }

    #[test]
    fn a_list_beside_a_thinned_array_is_thinned_alike() {
        with_arrays(&[], |host| {
            host.put("long", counting(&[60_000]));
            let logic = "<Logic hidden>\nlet t = arange(0.0, 60000.0, 1.0);\n</Logic>\n\n";
            let html = render(&format!("{logic}<LinePlot x={{t}} y={{array(\"long\")}} />\n"));
            shows(&html, &[]);
            assert_eq!(numbers(&html, "x"), numbers(&html, "y"));
            let html = render(&format!("{logic}<LinePlot y={{t}} />\n"));
            assert_eq!(numbers(&html, "y").len(), 60_000, "lists alone are left as they are");
        });
    }

    #[test]
    fn complex_empty_and_scalar() {
        with_arrays(&["complex64", "empty", "scalar"], |_| {
            fails(&render("<SurfacePlot z={array(\"complex64\")} />\n"), &["`.real()`"]);
            fails(&render("<LinePlot y={array(\"complex64\")[0]} />\n"), &["`.real()`"]);
            fails(&render("<SurfacePlot z={array(\"empty\")} />\n"), &["0×3"]);
            fails(&render("<LinePlot y={array(\"empty\")} />\n"), &["0×3"]);
            fails(&render("<SurfacePlot z={array(\"scalar\")} />\n"), &[]);
            fails(&render("<VolumePlot value={array(\"empty\")} />\n"), &["0×3"]);
        });
    }

    #[test]
    fn gaps() {
        with_arrays(&["special"], |host| {
            shows(&render("<LinePlot y={array(\"special\")} />\n"), &["\"y\":[null,null,null,-0.0]"]);
            host.put("holes", made(&[2, 2], &[f64::NAN, 1.0, f64::INFINITY, 2.0]));
            shows(&render("<SurfacePlot z={array(\"holes\")} />\n"), &["[[null,1.0],[null,2.0]]"]);
        });
    }

    #[test]
    fn a_changed_array_redraws() {
        with_arrays(&[], |host| {
            let key = || {
                let html = wrap_test_conundrum_content("");
                html.state.read_arc().logic.use_library(&crate::lang::runtime::state::ui_params::UIParams {
                    asset_base_url: Some("fluster-asset://".to_string()), ..Default::default()
                });
                let value = html.state.read_arc().logic.eval_expression("array(\"grid\")").unwrap();
                let props = ConundrumObject::default();
                let token = crate::parsers::conundrum::logic::token::ConundrumLogicToken::from_dynamic(&value).unwrap();
                props.data.insert("z".into(), crate::lang::elements::parsed_elements::ParsedElement::Logic(token));
                serde_json::to_string(&PlotInput::from_props(&props, "z").unwrap().unwrap()).unwrap()
            };
            host.put("grid", made(&[2, 2], &[1.0, 2.0, 3.0, 12345.0]));
            let first = key();
            assert_eq!(first, key());
            assert!(!first.contains("12345") && first.len() < 200, "{first}");
            host.put("grid", made(&[2, 2], &[1.0, 2.0, 3.0, 12346.0]));
            invalidate_array("grid".to_string());
            assert_ne!(first, key());
            shows(&render("<SurfacePlot z={array(\"grid\")} />\n"), &["12346"]);
        });
    }

    #[test]
    fn templates_get_the_numbers() {
        with_arrays(&["scalar"], |host| {
            host.put("grid", counting(&[2, 2]));
            let input = wrap_test_conundrum_content("");
            input.state.read_arc().logic.use_library(&crate::lang::runtime::state::ui_params::UIParams {
                asset_base_url: Some("fluster-asset://".to_string()), ..Default::default()
            });
            let map = input.state.read_arc().logic.eval_expression("#{ g: array(\"grid\") }").unwrap();
            assert_eq!(crate::ecosystem::templates::template_data::map_to_json(&map), Some(serde_json::json!({ "g": [[0.0, 1.0], [2.0, 3.0]] })));
        });
    }
}
