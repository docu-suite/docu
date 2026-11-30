use std::collections::BTreeMap;
use std::mem::take;

use crate::runtime_model::PcodeRuntimeScalar;

pub(crate) type PcodeArrayStates = BTreeMap<u16, PcodeRuntimeArray>;
pub(crate) type PcodeArrayBounds = Vec<(i32, i32)>;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PcodeRuntimeArray {
    Dense(Vec<PcodeRuntimeScalar>),
    // Indexed writes prove element values, not the declared array bounds.
    Sparse(BTreeMap<Vec<i32>, PcodeRuntimeScalar>),
    // Keep newly allocated slots unknown until their value or default type is proven.
    Bounded {
        bounds: PcodeArrayBounds,
        values: BTreeMap<Vec<i32>, PcodeRuntimeScalar>,
        element_type: Option<String>,
    },
}

impl Default for PcodeRuntimeArray {
    fn default() -> Self {
        Self::Sparse(BTreeMap::new())
    }
}

impl From<Vec<PcodeRuntimeScalar>> for PcodeRuntimeArray {
    fn from(values: Vec<PcodeRuntimeScalar>) -> Self {
        Self::Dense(values)
    }
}

pub(crate) fn array_contains(bounds: &[(i32, i32)], indices: &[i32]) -> bool {
    bounds.len() == indices.len()
        && bounds
            .iter()
            .zip(indices)
            .all(|(&(lower, upper), &index)| lower <= index && index <= upper)
}

impl PcodeRuntimeArray {
    pub(crate) fn typed(values: Vec<PcodeRuntimeScalar>, element_type: &str) -> Self {
        Self::Bounded {
            bounds: vec![(0, values.len() as i32 - 1)],
            values: values
                .into_iter()
                .enumerate()
                .map(|(index, value)| (vec![index as i32], value))
                .collect(),
            element_type: Some(element_type.to_owned()),
        }
    }

    pub(crate) fn element_type(&self) -> Option<&str> {
        match self {
            Self::Bounded { element_type, .. } => element_type.as_deref(),
            _ => None,
        }
    }

    pub(crate) fn bounds(&self) -> Option<PcodeArrayBounds> {
        match self {
            Self::Dense(values) => Some(vec![(0, values.len() as i32 - 1)]),
            Self::Sparse(_) => None,
            Self::Bounded { bounds, .. } => Some(bounds.clone()),
        }
    }

    pub(crate) fn get(&self, indices: &[i32]) -> Option<&PcodeRuntimeScalar> {
        match self {
            Self::Dense(values) => match indices {
                [index] => values.get(usize::try_from(*index).ok()?),
                _ => None,
            },
            Self::Sparse(values) => values.get(indices),
            Self::Bounded { bounds, values, .. } => array_contains(bounds, indices)
                .then(|| values.get(indices))
                .flatten(),
        }
    }

    pub(crate) fn set(&mut self, indices: Vec<i32>, value: PcodeRuntimeScalar) -> bool {
        if indices.is_empty() {
            return false;
        }
        match self {
            Self::Dense(values) => {
                let [index] = indices.as_slice() else {
                    return false;
                };
                let Some(slot) = usize::try_from(*index)
                    .ok()
                    .and_then(|index| values.get_mut(index))
                else {
                    return false;
                };
                *slot = value;
                true
            }
            Self::Sparse(values) => {
                values.insert(indices, value);
                true
            }
            Self::Bounded { bounds, values, .. } => {
                if !array_contains(bounds, &indices) {
                    return false;
                }
                values.insert(indices, value);
                true
            }
        }
    }

    pub(crate) fn invalidate(&mut self, indices: Option<&[i32]>) {
        match self {
            Self::Dense(values) => {
                let bounds = vec![(0, values.len() as i32 - 1)];
                let mut known: BTreeMap<_, _> = take(values)
                    .into_iter()
                    .enumerate()
                    .map(|(i, value)| (vec![i as i32], value))
                    .collect();
                if let Some(indices) = indices {
                    known.remove(indices);
                } else {
                    known.clear();
                }
                *self = Self::Bounded {
                    bounds,
                    values: known,
                    element_type: None,
                };
            }
            Self::Sparse(values) | Self::Bounded { values, .. } => {
                if let Some(indices) = indices {
                    values.remove(indices);
                } else {
                    values.clear();
                }
            }
        }
    }

    pub(crate) fn known_values(&self) -> Option<Vec<PcodeRuntimeScalar>> {
        match self {
            Self::Dense(values) => Some(values.clone()),
            Self::Sparse(_) => None,
            Self::Bounded { bounds, values, .. } => {
                let [(lower, upper)] = bounds.as_slice() else {
                    return None;
                };
                let len = *upper as i64 - *lower as i64 + 1;
                if usize::try_from(len).ok()? != values.len() {
                    return None;
                }
                Some(values.values().cloned().collect())
            }
        }
    }

    pub(crate) fn resized(&self, bounds: PcodeArrayBounds, element_type: Option<String>) -> Self {
        let (mut values, previous_type) = match self {
            Self::Dense(values) => (
                values
                    .iter()
                    .cloned()
                    .enumerate()
                    .map(|(i, v)| (vec![i as i32], v))
                    .collect(),
                None,
            ),
            Self::Bounded {
                values,
                element_type,
                ..
            } => (values.clone(), element_type.clone()),
            Self::Sparse(values) => (values.clone(), None),
        };
        values.retain(|indices, _| array_contains(&bounds, indices));
        Self::Bounded {
            bounds,
            values,
            element_type: element_type.or(previous_type),
        }
    }
}
