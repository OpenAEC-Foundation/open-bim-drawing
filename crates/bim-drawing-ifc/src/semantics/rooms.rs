//! Shared, consumer-selected display fields. No inference from geometry or string prefixes.
use super::*;

#[derive(Clone, Debug, Default)]
pub enum NumberMapping {
    #[default]
    None,
    Name,
    /// Request the corresponding property before reading the file.
    Property {
        set: String,
        name: String,
    },
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AreaField {
    #[default]
    Net,
    Gross,
}
#[derive(Clone, Debug, Default)]
pub struct RoomMapping {
    pub number: NumberMapping,
    pub preferred: AreaField,
}
#[derive(Clone, Debug)]
pub struct RoomValues {
    pub identity: RecordIdentity,
    pub name: Option<String>,
    pub long_name: Option<String>,
    pub display_name: Option<String>,
    pub number: Option<String>,
    pub number_property: Option<Resolution<PropertyValue>>,
    pub net: Resolution<AreaValue>,
    pub gross: Resolution<AreaValue>,
    pub preferred: AreaField,
}
impl RoomValues {
    /// A missing preferred area stays missing, even if the other field is present.
    pub fn preferred(&self) -> &Resolution<AreaValue> {
        match self.preferred {
            AreaField::Net => &self.net,
            AreaField::Gross => &self.gross,
        }
    }
}
impl SemanticIndex {
    pub fn room_values(
        &self,
        key: &RecordKey,
        mapping: &RoomMapping,
    ) -> Result<RoomValues, QueryError> {
        let id = self.check_key(key)?;
        let space = &self.spaces[self
            .spaces
            .binary_search_by_key(&id, |s| s.identity.key.step_id)
            .map_err(|_| QueryError::WrongRecord)?];
        let (number, number_property) = match &mapping.number {
            NumberMapping::None => (None, None),
            NumberMapping::Name => (space.name.clone(), None),
            NumberMapping::Property { set, name } => {
                let r = self.property(key, set, name)?;
                let text = r.value().and_then(PropertyValue::text).map(str::to_owned);
                (text, Some(r))
            }
        };
        Ok(RoomValues {
            identity: space.identity.clone(),
            name: space.name.clone(),
            long_name: space.long_name.clone(),
            display_name: space.long_name.clone().or_else(|| space.name.clone()),
            number,
            number_property,
            net: self.area(key, "NetFloorArea"),
            gross: self.area(key, "GrossFloorArea"),
            preferred: mapping.preferred,
        })
    }
}
