//! Text form of param values for the CLI: `plottery params` prints it, `--set` reads it.

use std::str::FromStr;

use anyhow::{anyhow, bail, Result};
use plottery_lib::{
    Angle, BundledFont, ColorRgb, FontStyle, Margin, Paper, PaperSize, Rect, SystemFont, V2i, V2,
};

use super::angle_unit::AngleUnit;
use super::distance::Distance;
use super::distance_unit::DistanceUnit;
use super::project_param::ProjectParam;
use super::project_param_data_enum::ProjectParamDataEnum;
use super::project_param_value::ProjectParamValue;
use super::project_params_list_wrapper::ProjectParamsListWrapper;

impl ProjectParamValue {
    /// The value in the syntax [`ProjectParamValue::set_from_text`] reads. Values that can't be
    /// set from text give a summary.
    pub fn to_text(&self) -> String {
        match self {
            Self::Float(val) | Self::FloatRanged { val, .. } => val.to_string(),
            Self::Int(val) | Self::IntRanged { val, .. } => val.to_string(),
            Self::Bool(val) => val.to_string(),
            Self::Enum(param_enum) => param_enum.selected.clone(),
            Self::DataEnum(data_enum) => data_enum.selected.clone(),
            Self::String(val) | Self::Font(val) => val.clone(),
            Self::SystemFont(font) => {
                let weight = (font.style.weight != FontStyle::default().weight)
                    .then(|| format!(":{}", font.style.weight));
                let italic = font.style.italic.then(|| ":italic".to_string());
                [Some(font.family.clone()), weight, italic]
                    .into_iter()
                    .flatten()
                    .collect()
            }
            Self::Angle { rad, unit } | Self::AngleRanged { rad, unit, .. } => {
                unit.text(Angle::from_rad(*rad))
            }
            Self::Distance { cm, unit } | Self::DistanceRanged { cm, unit, .. } => {
                unit.text(Distance::from_cm(*cm))
            }
            Self::Percent { val, .. } => format!("{}%", short_float(*val)),
            Self::V2(v) => format!("{},{}", v.x, v.y),
            Self::V2i(v) => format!("{},{}", v.x, v.y),
            Self::Rect(rect) => {
                let (bl, tr) = (rect.bl(), rect.tr());
                format!("{},{},{},{}", bl.x, bl.y, tr.x, tr.y)
            }
            Self::RangeF32 { min, max, .. } => format!("{min}..{max}"),
            Self::RangeI32 { min, max, .. } => format!("{min}..{max}"),
            Self::Color(color) => color.hex(),
            Self::Paper(paper) => paper_to_text(paper),
            Self::Seed(seed) => seed.current.to_string(),
            Self::Image(file) | Self::Svg(file) => {
                file.path.clone().unwrap_or_else(|| "none".to_string())
            }
            Self::Optional(optional) => match (optional.enabled, optional.value.as_ref()) {
                (false, _) => "off".to_string(),
                (true, Self::Struct(_)) => "on".to_string(),
                (true, inner) => inner.to_text(),
            },
            Self::Struct(param_struct) => format!("{} fields", param_struct.fields.len()),
            Self::Vec(param_vec) => format!("{} items", param_vec.items.len()),
            Self::Easing(easing) => {
                format!("{:?} {:.2}", easing.kind, easing.amount).to_lowercase()
            }
            Self::Curve2D(curve) => format!("{} points", curve.len()),
            Self::Curve2DNorm(curve) => format!("{} points", curve.len()),
        }
    }

    /// Sets the value from its [`ProjectParamValue::to_text`] form. Out of range values are errors.
    pub fn set_from_text(&mut self, text: &str) -> Result<()> {
        match self {
            Self::Float(val) => *val = parse(text)?,
            Self::FloatRanged { val, min, max } => *val = parse_in(text, *min, *max)?,
            Self::Int(val) => *val = parse(text)?,
            Self::IntRanged { val, min, max } => *val = parse_in(text, *min, *max)?,
            Self::Bool(val) => *val = parse(text)?,
            Self::Enum(param_enum) => {
                check_variant(text, &param_enum.variants)?;
                param_enum.selected = text.to_string();
            }
            Self::DataEnum(data_enum) => {
                check_variant(text, &data_enum.variant_names())?;
                data_enum.selected = text.to_string();
            }
            Self::String(val) => *val = text.to_string(),
            Self::Font(name) => {
                let font = BundledFont::from_name(text).ok_or_else(|| {
                    let names: Vec<&str> = BundledFont::ALL.iter().map(|f| f.name()).collect();
                    anyhow!("unknown font '{text}', use one of {}", names.join(" | "))
                })?;
                *name = font.name().to_string();
            }
            Self::SystemFont(font) => *font = parse_system_font(text)?,
            Self::Angle { rad, unit } => *rad = parse_angle(text, *unit)?,
            Self::AngleRanged {
                rad,
                unit,
                min,
                max,
            } => {
                let bound = |rad: f32| unit.text(Angle::from_rad(rad));
                let Some(value) = in_range(parse_angle(text, *unit)?, *min, *max, bound) else {
                    bail!("{text} is outside {}..{}", bound(*min), bound(*max));
                };
                *rad = value;
            }
            Self::Distance { cm, unit } => *cm = parse_distance(text, *unit)?,
            Self::DistanceRanged { cm, unit, min, max } => {
                let bound = |cm: f32| unit.text(Distance::from_cm(cm));
                let Some(value) = in_range(parse_distance(text, *unit)?, *min, *max, bound) else {
                    bail!("{text} is outside {}..{}", bound(*min), bound(*max));
                };
                *cm = value;
            }
            Self::Percent { val, min, max } => {
                let text = text.trim();
                let value: f32 = parse(text.strip_suffix('%').unwrap_or(text))?;
                let Some(value) = in_range(value, *min, *max, short_float) else {
                    bail!("{value} is outside {min}..{max}");
                };
                *val = value;
            }
            Self::V2(v) => {
                let (x, y) = parse_pair(text, ",")?;
                *v = V2::new(x, y);
            }
            Self::V2i(v) => {
                let (x, y) = parse_pair(text, ",")?;
                *v = V2i::new(x, y);
            }
            Self::Rect(rect) => *rect = parse_rect(text)?,
            Self::RangeF32 { min, max, bounds } => (*min, *max) = parse_range(text, *bounds)?,
            Self::RangeI32 { min, max, bounds } => (*min, *max) = parse_range(text, *bounds)?,
            Self::Color(color) => {
                *color = ColorRgb::from_hex(text)
                    .ok_or_else(|| anyhow!("'{text}' is not a color, use #rrggbb"))?
            }
            Self::Paper(paper) => *paper = parse_paper(text, paper.margin)?,
            Self::Seed(seed) => seed.set(parse(text)?),
            Self::Image(file) | Self::Svg(file) => {
                file.set((text != "none").then(|| text.to_string()))
            }
            Self::Optional(optional) => match text {
                "off" => optional.enabled = false,
                "on" => optional.enabled = true,
                _ if matches!(optional.value.as_ref(), Self::Struct(_)) => {
                    bail!("use on or off, set its fields as <name>.<field>")
                }
                _ => {
                    optional.value.set_from_text(text)?;
                    optional.enabled = true;
                }
            },
            Self::Struct(_) => bail!("is a struct, set its fields as <name>.<field>"),
            Self::Vec(_) => bail!("is a list, set its items as <name>.0, <name>.1, ..."),
            Self::Easing(_) | Self::Curve2D(_) | Self::Curve2DNorm(_) => {
                bail!("{} params are not settable from the CLI", self.type_name())
            }
        }
        Ok(())
    }
}

impl ProjectParamsListWrapper {
    /// Sets the param at a dotted path like `size`, `glow.radius` or `points.0` from text.
    /// Fields of an enum's selected variant are `<name>.<field>`.
    pub fn set(&mut self, path: &str, text: &str) -> Result<()> {
        let value = self.value_at_path_mut(path)?;
        value
            .set_from_text(text)
            .map_err(|e| anyhow!("{path}: {e}"))
    }

    /// The value at a dotted path as [`Self::set`] takes it, or an error that names what exists.
    pub fn value_at_path_mut(&mut self, path: &str) -> Result<&mut ProjectParamValue> {
        value_at_path(&mut self.list, path)
    }
}

fn value_at_path<'a>(
    list: &'a mut [ProjectParam],
    path: &str,
) -> Result<&'a mut ProjectParamValue> {
    let mut segments = path.split('.');
    let first = segments.next().unwrap_or_default();
    let mut value = field_mut(list, first, None)?;
    let mut walked = first.to_string();
    for segment in segments {
        value = match value {
            ProjectParamValue::Struct(param_struct) => {
                field_mut(&mut param_struct.fields, segment, Some(&walked))?
            }
            ProjectParamValue::Optional(optional) => match optional.value.as_mut() {
                ProjectParamValue::Struct(param_struct) => {
                    field_mut(&mut param_struct.fields, segment, Some(&walked))?
                }
                ProjectParamValue::DataEnum(data_enum) => {
                    variant_field_mut(data_enum, segment, &walked)?
                }
                inner => bail!(
                    "'{walked}' is an option<{}> without fields",
                    inner.type_name()
                ),
            },
            ProjectParamValue::DataEnum(data_enum) => {
                variant_field_mut(data_enum, segment, &walked)?
            }
            ProjectParamValue::Vec(param_vec) => {
                let len = param_vec.items.len();
                segment
                    .parse::<usize>()
                    .ok()
                    // `parse` also takes `+1` and `01`, but paths are compared as text: an item has one path
                    .filter(|i| i.to_string() == segment)
                    .and_then(|i| param_vec.items.get_mut(i))
                    .ok_or_else(|| match len {
                        0 => anyhow!("'{walked}' has no items"),
                        _ => anyhow!(
                            "'{walked}' has {len} items, use an index from 0 to {}",
                            len - 1
                        ),
                    })?
            }
            other => bail!("'{walked}' is a {} without fields", other.type_name()),
        };
        walked = format!("{walked}.{segment}");
    }
    Ok(value)
}

fn field_mut<'a>(
    list: &'a mut [ProjectParam],
    name: &str,
    parent: Option<&str>,
) -> Result<&'a mut ProjectParamValue> {
    match list.iter().position(|param| param.name == name) {
        Some(i) => Ok(&mut list[i].value),
        None => {
            let names: Vec<&str> = list.iter().map(|param| param.name.as_str()).collect();
            match parent {
                Some(parent) => bail!(
                    "'{parent}' has no field '{name}', fields are: {}",
                    names.join(", ")
                ),
                None => bail!("unknown param '{name}', params are: {}", names.join(", ")),
            }
        }
    }
}

/// The field `name` of the selected variant, with a hint when it belongs to another one.
fn variant_field_mut<'a>(
    data_enum: &'a mut ProjectParamDataEnum,
    name: &str,
    parent: &str,
) -> Result<&'a mut ProjectParamValue> {
    let selected = data_enum.selected.clone();
    if !data_enum.selected_fields().iter().any(|f| f.name == name) {
        let owner = data_enum
            .variants
            .iter()
            .find(|variant| variant.fields.iter().any(|f| f.name == name));
        if let Some(owner) = owner {
            bail!(
                "'{name}' is a field of {}, but '{parent}' is {selected}, set {parent}={} first",
                owner.name,
                owner.name
            );
        }
        if data_enum.selected_fields().is_empty() {
            bail!("'{parent}' is {selected}, which has no fields");
        }
    }
    field_mut(data_enum.selected_fields_mut(), name, Some(parent))
}

fn check_variant(text: &str, variants: &[String]) -> Result<()> {
    if !variants.iter().any(|v| v == text) {
        bail!(
            "'{text}' is not a variant, use one of {}",
            variants.join(" | ")
        );
    }
    Ok(())
}

fn parse<T: FromStr>(text: &str) -> Result<T> {
    text.trim().parse().map_err(|_| {
        anyhow!(
            "'{text}' is not a valid {}",
            std::any::type_name::<T>()
                .rsplit("::")
                .next()
                .unwrap_or("value")
        )
    })
}

fn parse_in<T: FromStr + PartialOrd + std::fmt::Display>(text: &str, min: T, max: T) -> Result<T> {
    let value = parse(text)?;
    // Written so that NaN is outside too.
    if !(value >= min && value <= max) {
        bail!("{value} is outside {min}..{max}");
    }
    Ok(value)
}

/// `value` if it is in `min..=max`, or the end of the range that `to_text` writes like `value`:
/// a text has four decimals, so that of an end can read as a value just outside. NaN is outside.
fn in_range(value: f32, min: f32, max: f32, to_text: impl Fn(f32) -> String) -> Option<f32> {
    if value >= min && value <= max {
        return Some(value);
    }
    let text = to_text(value);
    [min, max].into_iter().find(|end| to_text(*end) == text)
}

fn parse_pair<T: FromStr>(text: &str, separator: &str) -> Result<(T, T)> {
    let (a, b) = text
        .split_once(separator)
        .ok_or_else(|| anyhow!("'{text}' needs two values like 1{separator}2"))?;
    Ok((parse(a)?, parse(b)?))
}

/// `left,bottom,right,top` in cm; corners given the wrong way round are swapped.
fn parse_rect(text: &str) -> Result<Rect> {
    let numbers = text.split(',').map(parse).collect::<Result<Vec<f32>>>();
    match numbers.as_deref() {
        Ok(&[left, bottom, right, top]) => {
            Ok(Rect::new(V2::new(left, bottom), V2::new(right, top)))
        }
        _ => bail!("'{text}' is not a rect, use left,bottom,right,top like 1,2,10,15"),
    }
}

fn parse_range<T: FromStr + PartialOrd + Copy + std::fmt::Display>(
    text: &str,
    bounds: Option<(T, T)>,
) -> Result<(T, T)> {
    let (min, max) = match bounds {
        Some((low, high)) => {
            let (min, max) = text
                .split_once("..")
                .ok_or_else(|| anyhow!("'{text}' needs two values like 1..2"))?;
            (parse_in(min, low, high)?, parse_in(max, low, high)?)
        }
        None => parse_pair(text, "..")?,
    };
    if min > max {
        bail!("{min} is larger than {max}");
    }
    Ok((min, max))
}

/// Radians from `45deg`, `0.25rot` or `1.2rad`; a plain number is in `unit`.
fn parse_angle(text: &str, unit: AngleUnit) -> Result<f32> {
    let text = text.trim();
    let (number, unit) = AngleUnit::ALL
        .iter()
        .find_map(|u| text.strip_suffix(u.short_name()).map(|n| (n, *u)))
        .unwrap_or((text, unit));
    let value: f32 = parse(number)
        .map_err(|_| anyhow!("'{text}' is not an angle, use e.g. 45deg, 0.25rot or 1.2rad"))?;
    Ok(unit.to_angle(value).to_rad())
}

/// Centimeters from `5mm`, `1.2cm` or `0.5m`; a plain number is in `unit`.
fn parse_distance(text: &str, unit: DistanceUnit) -> Result<f32> {
    let text = text.trim();
    let (number, unit) = DistanceUnit::ALL
        .iter()
        .find_map(|u| text.strip_suffix(u.short_name()).map(|n| (n, *u)))
        .unwrap_or((text, unit));
    let value: f32 = parse(number.trim())
        .map_err(|_| anyhow!("'{text}' is not a distance, use e.g. 5mm, 1.2cm or 0.5m"))?;
    Ok(unit.to_distance(value).cm())
}

/// `Helvetica Neue`, `Helvetica Neue:700`, `Helvetica Neue:italic` or `Helvetica Neue:700:italic`.
fn parse_system_font(text: &str) -> Result<SystemFont> {
    let usage = || anyhow!("'{text}' is not a font, use family[:weight][:italic], e.g. Futura:700");
    let mut parts = text.split(':').map(str::trim);
    let family = parts.next().filter(|family| !family.is_empty());
    parts.try_fold(SystemFont::new(family.ok_or_else(usage)?), |font, part| {
        if part == "italic" {
            return Ok(font.with_italic(true));
        }
        part.parse::<f32>()
            .ok()
            .filter(|weight| (1.0..=1000.0).contains(weight))
            .map(|weight| font.with_weight(weight))
            .ok_or_else(usage)
    })
}

fn paper_to_text(paper: &Paper) -> String {
    let size = match paper.size {
        PaperSize::DinA(number) => format!("A{number}"),
        PaperSize::DinB(number) => format!("B{number}"),
        PaperSize::Custom(size) => format!("{}x{}", size.x, size.y),
    };
    if paper.landscape {
        format!("{size} landscape")
    } else {
        size
    }
}

/// `A4`, `B3 landscape` or `30x40` in cm, keeping `margin`.
fn parse_paper(text: &str, margin: Margin) -> Result<Paper> {
    let usage = || anyhow!("'{text}' is not a paper, use e.g. A4, A3 landscape or 30x40 (cm)");
    let mut words = text.split_whitespace().map(str::to_lowercase);
    let size_word = words.next().ok_or_else(usage)?;
    let din_number = |n: &str| n.parse::<u8>().ok().filter(|n| *n <= 10);
    let size = if let Some(n) = size_word.strip_prefix('a').and_then(din_number) {
        PaperSize::DinA(n)
    } else if let Some(n) = size_word.strip_prefix('b').and_then(din_number) {
        PaperSize::DinB(n)
    } else {
        let (x, y) = parse_pair::<f32>(&size_word, "x").map_err(|_| usage())?;
        if x <= 0.0 || y <= 0.0 {
            return Err(usage());
        }
        PaperSize::Custom(V2::new(x, y))
    };
    let landscape = match words.next().as_deref() {
        None | Some("portrait") => false,
        Some("landscape") => true,
        Some(_) => return Err(usage()),
    };
    if words.next().is_some() {
        return Err(usage());
    }
    Ok(Paper::new(size, landscape, margin))
}

/// At most four decimals, so unit conversions don't print as `45.000004`.
pub(super) fn short_float(value: f32) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    match text {
        "-0" => "0".to_string(),
        _ => text.to_string(),
    }
}
