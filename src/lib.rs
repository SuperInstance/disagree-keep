//! Keep every integer reading of one named quantity.
//!
//! Two depth sounders that read 2000 mm and 30000 mm stay two readings.
//! The crate does not emit 16000 mm, a median, or a chosen winner.

/// One present reading. A missing source is omitted by the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub source: String,
    pub quantity: String,
    pub value: i64,
    pub scale: u32,
}

/// What the set of readings is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    Agree {
        quantity: String,
        value: i64,
        scale: u32,
        sources: Vec<String>,
    },
    Disagree {
        quantity: String,
        scale: u32,
        readings: Vec<Reading>,
        spread: i64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeepError {
    Empty,
    MixedQuantity,
    MixedScale,
    DuplicateSource,
    SpreadOverflow,
}

/// Keep the readings. Agreement requires every value to be identical.
pub fn keep(readings: &[Reading]) -> Result<Kept, KeepError> {
    let first = readings.first().ok_or(KeepError::Empty)?;
    let mut sources = Vec::new();
    for reading in readings {
        if reading.quantity != first.quantity {
            return Err(KeepError::MixedQuantity);
        }
        if reading.scale != first.scale {
            return Err(KeepError::MixedScale);
        }
        if sources.iter().any(|source| source == &reading.source) {
            return Err(KeepError::DuplicateSource);
        }
        sources.push(reading.source.clone());
    }
    let mut min = first.value;
    let mut max = first.value;
    for reading in readings {
        min = min.min(reading.value);
        max = max.max(reading.value);
    }
    if min == max {
        return Ok(Kept::Agree {
            quantity: first.quantity.clone(),
            value: first.value,
            scale: first.scale,
            sources,
        });
    }
    let spread = max.checked_sub(min).ok_or(KeepError::SpreadOverflow)?;
    Ok(Kept::Disagree {
        quantity: first.quantity.clone(),
        scale: first.scale,
        readings: readings.to_vec(),
        spread,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn depth(source: &str, value: i64) -> Reading {
        Reading {
            source: source.to_string(),
            quantity: "depth_mm".to_string(),
            value,
            scale: 1,
        }
    }

    #[test]
    fn two_sounders_that_disagree_stay_two_readings() {
        let kept = keep(&[depth("dpt", 2000), depth("dbt", 30000)]).unwrap();
        match kept {
            Kept::Disagree {
                spread, readings, ..
            } => {
                assert_eq!(spread, 28000);
                assert_eq!(readings.len(), 2);
                assert_eq!(readings[0].value, 2000);
                assert_eq!(readings[1].value, 30000);
            }
            Kept::Agree { .. } => panic!("disagreeing depths were blended"),
        }
    }

    #[test]
    fn identical_readings_agree_and_keep_both_sources() {
        let kept = keep(&[depth("dpt", 1500), depth("dbt", 1500)]).unwrap();
        match kept {
            Kept::Agree { value, sources, .. } => {
                assert_eq!(value, 1500);
                assert_eq!(sources, vec!["dpt".to_string(), "dbt".to_string()]);
            }
            Kept::Disagree { .. } => panic!("identical depths were split"),
        }
    }

    #[test]
    fn empty_input_is_refused() {
        assert_eq!(keep(&[]), Err(KeepError::Empty));
    }

    #[test]
    fn mixed_quantity_is_refused() {
        let heading = Reading {
            source: "hdt".to_string(),
            quantity: "heading_e1deg".to_string(),
            value: 1234,
            scale: 10,
        };
        assert_eq!(
            keep(&[depth("dpt", 1500), heading]),
            Err(KeepError::MixedQuantity)
        );
    }

    #[test]
    fn mixed_scale_is_refused() {
        let mut other = depth("dbt", 1500);
        other.scale = 1000;
        assert_eq!(
            keep(&[depth("dpt", 1500), other]),
            Err(KeepError::MixedScale)
        );
    }
}
