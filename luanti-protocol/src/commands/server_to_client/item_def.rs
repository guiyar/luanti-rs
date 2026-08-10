use crate::types::{
    Array16, Array32, Option16, Pair, PointabilityType, SColor, SoundSpec, TileAnimationParams,
    Wrapped16, ZStdCompressed,
};
use crate::wire::{
    deser::{Deserialize, DeserializeResult, Deserializer},
    ser::{Serialize, SerializeResult, Serializer},
};
#[allow(unused_imports)]
use anyhow::bail;
use glam::Vec3;
use luanti_protocol_derive::{LuantiDeserialize, LuantiSerialize};

#[derive(Debug, Clone, PartialEq, LuantiSerialize, LuantiDeserialize)]
pub struct ItemdefCommand {
    #[wrap(ZStdCompressed<ItemdefList>)]
    pub item_def: ItemdefList,
}

#[derive(Debug, Clone, PartialEq, LuantiSerialize, LuantiDeserialize)]
pub struct ItemdefList {
    pub itemdef_manager_version: u8,
    #[wrap(Array16<Wrapped16<ItemDef>>)]
    pub defs: Vec<ItemDef>,
    #[wrap(Array16<ItemAlias>)]
    pub aliases: Vec<ItemAlias>,
}

#[derive(Debug, Clone, PartialEq, LuantiSerialize, LuantiDeserialize)]
pub struct ItemImageDef {
    pub name: String,
    pub animation: TileAnimationParams,
}

impl ItemImageDef {
    pub fn plain(name: String) -> Self {
        Self {
            name,
            animation: TileAnimationParams::None,
        }
    }
}

/// Touch interaction modes, matching Luanti's TouchInteractionMode enum.
/// 0 = LONG_DIG_SHORT_PLACE, 1 = SHORT_DIG_LONG_PLACE, 2 = USER (resolved client-side)
#[derive(Debug, Clone, PartialEq, LuantiSerialize, LuantiDeserialize)]
pub struct TouchInteraction {
    pub pointed_nothing: u8,
    pub pointed_node: u8,
    pub pointed_object: u8,
}

impl TouchInteraction {
    pub const USER: u8 = 2;

    pub fn all_user() -> Self {
        Self {
            pointed_nothing: Self::USER,
            pointed_node: Self::USER,
            pointed_object: Self::USER,
        }
    }
}

/// Pointabilities for nodes/objects: which items can point at which targets.
/// Serialized as u8 version=0, then 4 maps (nodes, node_groups, objects, object_groups),
/// each as u32 count + (u16 String name + u8 PointabilityType) pairs.
#[derive(Debug, Clone, PartialEq)]
pub struct Pointabilities {
    pub nodes: Vec<(String, PointabilityType)>,
    pub node_groups: Vec<(String, PointabilityType)>,
    pub objects: Vec<(String, PointabilityType)>,
    pub object_groups: Vec<(String, PointabilityType)>,
}

impl Pointabilities {
    pub fn empty() -> Self {
        Self {
            nodes: Vec::new(),
            node_groups: Vec::new(),
            objects: Vec::new(),
            object_groups: Vec::new(),
        }
    }
}

impl Serialize for Pointabilities {
    type Input = Self;
    fn serialize<S: Serializer>(value: &Self::Input, ser: &mut S) -> SerializeResult {
        u8::serialize(&0, ser)?; // version
        for map in [
            &value.nodes,
            &value.node_groups,
            &value.objects,
            &value.object_groups,
        ] {
            u32::serialize(&u32::try_from(map.len())?, ser)?;
            for (name, pt) in map {
                String::serialize(name, ser)?;
                PointabilityType::serialize(pt, ser)?;
            }
        }
        Ok(())
    }
}

impl Deserialize for Pointabilities {
    type Output = Self;
    fn deserialize(deser: &mut Deserializer<'_>) -> DeserializeResult<Self> {
        let _version = u8::deserialize(deser)?;
        let mut maps: [Vec<(String, PointabilityType)>; 4] = Default::default();
        for entry in &mut maps {
            let count = u32::deserialize(deser)? as usize;
            let mut map = Vec::with_capacity(count);
            for _ in 0..count {
                let name = String::deserialize(deser)?;
                let pt = PointabilityType::deserialize(deser)?;
                map.push((name, pt));
            }
            *entry = map;
        }
        let [nodes, node_groups, objects, object_groups] = maps;
        Ok(Pointabilities {
            nodes,
            node_groups,
            objects,
            object_groups,
        })
    }
}

#[derive(Debug, Clone, PartialEq, LuantiSerialize, LuantiDeserialize)]
pub enum WearBarBlendMode {
    Constant,
    Linear,
}

/// Wear bar color gradient params. Serialized as: u8 version=1, u8 blend, u16 count,
/// then for each stop: f32 key + SColor (ARGB8).
#[derive(Debug, Clone, PartialEq)]
pub struct WearBarParams {
    pub blend: WearBarBlendMode,
    pub color_stops: Vec<(f32, SColor)>,
}

impl Serialize for WearBarParams {
    type Input = Self;
    fn serialize<S: Serializer>(value: &Self::Input, ser: &mut S) -> SerializeResult {
        u8::serialize(&1, ser)?; // version
        WearBarBlendMode::serialize(&value.blend, ser)?;
        u16::serialize(&u16::try_from(value.color_stops.len())?, ser)?;
        for (key, color) in &value.color_stops {
            f32::serialize(key, ser)?;
            SColor::serialize(color, ser)?;
        }
        Ok(())
    }
}

impl Deserialize for WearBarParams {
    type Output = Self;
    fn deserialize(deser: &mut Deserializer<'_>) -> DeserializeResult<Self> {
        let _version = u8::deserialize(deser)?;
        let blend = WearBarBlendMode::deserialize(deser)?;
        let count = u16::deserialize(deser)? as usize;
        let mut color_stops = Vec::with_capacity(count);
        for _ in 0..count {
            let key = f32::deserialize(deser)?;
            let color = SColor::deserialize(deser)?;
            color_stops.push((key, color));
        }
        Ok(WearBarParams { blend, color_stops })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemDef {
    pub version: u8,
    pub item_type: ItemType,
    pub name: String,
    pub description: String,
    pub inventory_image: ItemImageDef,
    pub wield_image: ItemImageDef,
    pub wield_scale: Vec3,
    pub stack_max: i16,
    pub usable: bool,
    pub liquids_pointable: bool,
    pub tool_capabilities: Option16<ToolCapabilities>,
    pub groups: Vec<(String, i16)>,
    pub node_placement_prediction: String,
    pub sound_place: SoundSpec,
    pub sound_place_failed: SoundSpec,
    pub range: f32,
    pub palette_image: String,
    pub color: SColor,
    pub inventory_overlay: ItemImageDef,
    pub wield_overlay: ItemImageDef,
    pub short_description: String,
    pub sound_use: SoundSpec,
    pub sound_use_air: SoundSpec,
    /// Serialized as u8(has_value) + optional u8(value), NOT as a trailing Option<T>.
    pub place_param2: Option<u8>,
    pub wallmounted_rotate_vertical: bool,
    pub touch_interaction: TouchInteraction,
    /// Serialized as u16 string (empty = None).
    pub pointabilities: Option16<Pointabilities>,
    /// Serialized as u8(has_value) + optional WearBarParams data.
    pub wear_bar_params: Option<WearBarParams>,
}

impl Serialize for ItemDef {
    type Input = Self;
    fn serialize<S: Serializer>(value: &Self::Input, ser: &mut S) -> SerializeResult {
        u8::serialize(&value.version, ser)?;
        ItemType::serialize(&value.item_type, ser)?;
        String::serialize(&value.name, ser)?;
        String::serialize(&value.description, ser)?;
        ItemImageDef::serialize(&value.inventory_image, ser)?;
        ItemImageDef::serialize(&value.wield_image, ser)?;
        Vec3::serialize(&value.wield_scale, ser)?;
        i16::serialize(&value.stack_max, ser)?;
        bool::serialize(&value.usable, ser)?;
        bool::serialize(&value.liquids_pointable, ser)?;
        <Option16<ToolCapabilities> as Serialize>::serialize(&value.tool_capabilities, ser)?;
        <Array16<Pair<String, i16>> as Serialize>::serialize(&value.groups, ser)?;
        String::serialize(&value.node_placement_prediction, ser)?;
        SoundSpec::serialize(&value.sound_place, ser)?;
        SoundSpec::serialize(&value.sound_place_failed, ser)?;
        f32::serialize(&value.range, ser)?;
        String::serialize(&value.palette_image, ser)?;
        SColor::serialize(&value.color, ser)?;
        ItemImageDef::serialize(&value.inventory_overlay, ser)?;
        ItemImageDef::serialize(&value.wield_overlay, ser)?;
        String::serialize(&value.short_description, ser)?;
        SoundSpec::serialize(&value.sound_use, ser)?;
        SoundSpec::serialize(&value.sound_use_air, ser)?;
        match &value.place_param2 {
            Some(v) => {
                u8::serialize(&1, ser)?;
                u8::serialize(v, ser)?;
            }
            None => {
                u8::serialize(&0, ser)?;
            }
        }
        bool::serialize(&value.wallmounted_rotate_vertical, ser)?;
        TouchInteraction::serialize(&value.touch_interaction, ser)?;
        <Option16<Pointabilities> as Serialize>::serialize(&value.pointabilities, ser)?;
        match &value.wear_bar_params {
            Some(v) => {
                u8::serialize(&1, ser)?;
                WearBarParams::serialize(v, ser)?;
            }
            None => {
                u8::serialize(&0, ser)?;
            }
        }
        Ok(())
    }
}

impl Deserialize for ItemDef {
    type Output = Self;
    fn deserialize(deser: &mut Deserializer<'_>) -> DeserializeResult<Self> {
        let version = u8::deserialize(deser)?;
        let item_type = ItemType::deserialize(deser)?;
        let name = String::deserialize(deser)?;
        let description = String::deserialize(deser)?;
        let inventory_image = ItemImageDef::deserialize(deser)?;
        let wield_image = ItemImageDef::deserialize(deser)?;
        let wield_scale = Vec3::deserialize(deser)?;
        let stack_max = i16::deserialize(deser)?;
        let usable = bool::deserialize(deser)?;
        let liquids_pointable = bool::deserialize(deser)?;
        let tool_capabilities =
            <Option16<ToolCapabilities> as Deserialize>::deserialize(deser)?;
        let groups = <Array16<Pair<String, i16>> as Deserialize>::deserialize(deser)?;
        let node_placement_prediction = String::deserialize(deser)?;
        let sound_place = SoundSpec::deserialize(deser)?;
        let sound_place_failed = SoundSpec::deserialize(deser)?;
        let range = f32::deserialize(deser)?;
        let palette_image = String::deserialize(deser)?;
        let color = SColor::deserialize(deser)?;
        let inventory_overlay = ItemImageDef::deserialize(deser)?;
        let wield_overlay = ItemImageDef::deserialize(deser)?;
        let short_description = String::deserialize(deser)?;
        let sound_use = SoundSpec::deserialize(deser)?;
        let sound_use_air = SoundSpec::deserialize(deser)?;
        let place_param2 = if u8::deserialize(deser)? != 0 {
            Some(u8::deserialize(deser)?)
        } else {
            None
        };
        let wallmounted_rotate_vertical = bool::deserialize(deser)?;
        let touch_interaction = TouchInteraction::deserialize(deser)?;
        let pointabilities =
            <Option16<Pointabilities> as Deserialize>::deserialize(deser)?;
        let wear_bar_params = if u8::deserialize(deser)? != 0 {
            Some(WearBarParams::deserialize(deser)?)
        } else {
            None
        };
        Ok(ItemDef {
            version,
            item_type,
            name,
            description,
            inventory_image,
            wield_image,
            wield_scale,
            stack_max,
            usable,
            liquids_pointable,
            tool_capabilities,
            groups,
            node_placement_prediction,
            sound_place,
            sound_place_failed,
            range,
            palette_image,
            color,
            inventory_overlay,
            wield_overlay,
            short_description,
            sound_use,
            sound_use_air,
            place_param2,
            wallmounted_rotate_vertical,
            touch_interaction,
            pointabilities,
            wear_bar_params,
        })
    }
}

#[derive(Debug, Clone, PartialEq, LuantiSerialize, LuantiDeserialize)]
pub struct ItemAlias {
    pub name: String,
    pub convert_to: String,
}

#[derive(Debug, Clone, PartialEq, LuantiSerialize, LuantiDeserialize)]
pub struct ToolCapabilities {
    pub version: u8,
    pub full_punch_interval: f32,
    pub max_drop_level: i16,
    // (name, tool group cap)
    #[wrap(Array32<Pair<String, ToolGroupCap>>)]
    pub group_caps: Vec<(String, ToolGroupCap)>,
    // (name, rating)
    #[wrap(Array32<Pair<String, i16>>)]
    pub damage_groups: Vec<(String, i16)>,
    pub punch_attack_uses: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, LuantiSerialize, LuantiDeserialize)]
pub struct ToolGroupCap {
    pub uses: i16,
    pub maxlevel: i16,
    // (level, time)
    #[wrap(Array32<Pair<i16, f32>>)]
    pub times: Vec<(i16, f32)>,
}

#[derive(Debug, Clone, PartialEq, LuantiSerialize, LuantiDeserialize)]
pub enum ItemType {
    None,
    Node,
    Craft,
    Tool,
}
