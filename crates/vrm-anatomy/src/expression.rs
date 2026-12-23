//! VRM 表情（Expression / BlendShape）パース
//!
//! VRM 1.0 の `VRMC_vrm.expressions` と VRM 0.x の `VRM.blendShapeMaster` を読み取り、
//! preset 名・MorphTarget bind・override 挙動を共通モデルに正規化する。
//!
//! レンダラ非依存：morph weight をどう適用するかは consumer 側の責務。

use std::collections::{HashMap, HashSet};

/// VRM 1.0 標準 preset 名（VRM 0.x は内部で 1.0 名に正規化）。
///
/// `aa` / `ih` / `ou` / `ee` / `oh` は viseme（母音口形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExpressionPreset {
    Happy,
    Angry,
    Sad,
    Relaxed,
    Surprised,
    Neutral,
    Aa,
    Ih,
    Ou,
    Ee,
    Oh,
    Blink,
    BlinkLeft,
    BlinkRight,
    LookUp,
    LookDown,
    LookLeft,
    LookRight,
}

impl ExpressionPreset {
    pub fn as_str(self) -> &'static str {
        match self {
            ExpressionPreset::Happy => "happy",
            ExpressionPreset::Angry => "angry",
            ExpressionPreset::Sad => "sad",
            ExpressionPreset::Relaxed => "relaxed",
            ExpressionPreset::Surprised => "surprised",
            ExpressionPreset::Neutral => "neutral",
            ExpressionPreset::Aa => "aa",
            ExpressionPreset::Ih => "ih",
            ExpressionPreset::Ou => "ou",
            ExpressionPreset::Ee => "ee",
            ExpressionPreset::Oh => "oh",
            ExpressionPreset::Blink => "blink",
            ExpressionPreset::BlinkLeft => "blinkLeft",
            ExpressionPreset::BlinkRight => "blinkRight",
            ExpressionPreset::LookUp => "lookUp",
            ExpressionPreset::LookDown => "lookDown",
            ExpressionPreset::LookLeft => "lookLeft",
            ExpressionPreset::LookRight => "lookRight",
        }
    }

    /// VRM 1.0 / 0.x の preset 名（lowercase 揺れ含む）から enum を解決。
    pub fn from_any(name: &str) -> Option<Self> {
        let lc = name.to_ascii_lowercase();
        Some(match lc.as_str() {
            "happy" | "joy" => ExpressionPreset::Happy,
            "angry" => ExpressionPreset::Angry,
            "sad" | "sorrow" => ExpressionPreset::Sad,
            "relaxed" | "fun" => ExpressionPreset::Relaxed,
            "surprised" => ExpressionPreset::Surprised,
            "neutral" => ExpressionPreset::Neutral,
            "aa" | "a" => ExpressionPreset::Aa,
            "ih" | "i" => ExpressionPreset::Ih,
            "ou" | "u" => ExpressionPreset::Ou,
            "ee" | "e" => ExpressionPreset::Ee,
            "oh" | "o" => ExpressionPreset::Oh,
            "blink" => ExpressionPreset::Blink,
            "blinkleft" | "blink_l" => ExpressionPreset::BlinkLeft,
            "blinkright" | "blink_r" => ExpressionPreset::BlinkRight,
            "lookup" => ExpressionPreset::LookUp,
            "lookdown" => ExpressionPreset::LookDown,
            "lookleft" => ExpressionPreset::LookLeft,
            "lookright" => ExpressionPreset::LookRight,
            _ => return None,
        })
    }
}

/// override の挙動（他の表情を抑制するか）。VRM 1.0 規格準拠。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverrideMode {
    None,
    Block,
    Blend,
}

impl OverrideMode {
    fn from_str(s: &str) -> Self {
        match s {
            "block" => OverrideMode::Block,
            "blend" => OverrideMode::Blend,
            _ => OverrideMode::None,
        }
    }
}

/// MorphTarget への weight 適用。
///
/// VRM 1.0: `{node, index, weight}` の node は glTF nodes 配列の index。
/// VRM 0.x: `{mesh, index, weight}` の mesh は glTF meshes 配列の index。
/// 内部表現では VRM 0.x の mesh index も `target` に格納し、`addressing` で区別する。
#[derive(Debug, Clone)]
pub struct MorphTargetBind {
    pub addressing: MorphAddressing,
    /// VRM 1.0: glTF node index / VRM 0.x: glTF mesh index
    pub target: usize,
    /// メッシュ primitives.targets 配列の index
    pub index: usize,
    /// 0.0 〜 1.0 に正規化済み（VRM 0.x の 0-100 は読込時に /100 する）
    pub weight: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MorphAddressing {
    /// VRM 1.0: target は glTF node index
    NodeIndex,
    /// VRM 0.x: target は glTF mesh index
    MeshIndex,
}

/// 1 つの表情定義。
#[derive(Debug, Clone)]
pub struct Expression {
    /// preset 名（標準 18 種のいずれか）または custom
    pub kind: ExpressionKind,
    pub morph_target_binds: Vec<MorphTargetBind>,
    /// アクティブ時に 0/1 にスナップする（中間値を取らない）
    pub is_binary: bool,
    pub override_blink: OverrideMode,
    pub override_look_at: OverrideMode,
    pub override_mouth: OverrideMode,
}

#[derive(Debug, Clone)]
pub enum ExpressionKind {
    Preset(ExpressionPreset),
    Custom(String),
}

/// VRM モデル 1 体分の表情コレクション。
#[derive(Debug, Clone, Default)]
pub struct Expressions {
    pub presets: HashMap<ExpressionPreset, Expression>,
    pub custom: HashMap<String, Expression>,
}

impl Expressions {
    pub fn get_preset(&self, preset: ExpressionPreset) -> Option<&Expression> {
        self.presets.get(&preset)
    }

    pub fn get_custom(&self, name: &str) -> Option<&Expression> {
        self.custom.get(name)
    }
}

/// VRM 1.0 (`VRMC_vrm.expressions`) パース。
pub fn parse_vrmc_expressions(extensions: &serde_json::Value) -> Option<Expressions> {
    let vrmc = extensions.get("VRMC_vrm")?;
    let expressions = vrmc.get("expressions")?;
    let mut out = Expressions::default();

    if let Some(presets) = expressions.get("preset").and_then(|v| v.as_object()) {
        for (name, body) in presets {
            let Some(preset) = ExpressionPreset::from_any(name) else { continue };
            let expr = parse_vrm1_expression_body(body, ExpressionKind::Preset(preset));
            out.presets.insert(preset, expr);
        }
    }

    if let Some(customs) = expressions.get("custom").and_then(|v| v.as_object()) {
        for (name, body) in customs {
            let expr = parse_vrm1_expression_body(body, ExpressionKind::Custom(name.clone()));
            out.custom.insert(name.clone(), expr);
        }
    }

    if out.presets.is_empty() && out.custom.is_empty() {
        return None;
    }
    Some(out)
}

fn parse_vrm1_expression_body(body: &serde_json::Value, kind: ExpressionKind) -> Expression {
    let binds = body
        .get("morphTargetBinds")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|b| {
                    Some(MorphTargetBind {
                        addressing: MorphAddressing::NodeIndex,
                        target: b.get("node")?.as_u64()? as usize,
                        index: b.get("index")?.as_u64()? as usize,
                        weight: b.get("weight").and_then(|w| w.as_f64()).unwrap_or(1.0) as f32,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Expression {
        kind,
        morph_target_binds: binds,
        is_binary: body.get("isBinary").and_then(|v| v.as_bool()).unwrap_or(false),
        override_blink: body
            .get("overrideBlink")
            .and_then(|v| v.as_str())
            .map(OverrideMode::from_str)
            .unwrap_or(OverrideMode::None),
        override_look_at: body
            .get("overrideLookAt")
            .and_then(|v| v.as_str())
            .map(OverrideMode::from_str)
            .unwrap_or(OverrideMode::None),
        override_mouth: body
            .get("overrideMouth")
            .and_then(|v| v.as_str())
            .map(OverrideMode::from_str)
            .unwrap_or(OverrideMode::None),
    }
}

/// VRM 0.x (`VRM.blendShapeMaster`) パース。weight は /100 して 0..1 に正規化。
pub fn parse_vrm0_blend_shapes(extensions: &serde_json::Value) -> Option<Expressions> {
    let vrm = extensions.get("VRM")?;
    let master = vrm.get("blendShapeMaster")?;
    let groups = master.get("blendShapeGroups")?.as_array()?;
    let mut out = Expressions::default();

    let explicit_preset = |group: &serde_json::Value| {
        ExpressionPreset::from_any(group.get("presetName")?.as_str()?)
    };
    let explicit: HashSet<ExpressionPreset> = groups.iter().filter_map(explicit_preset).collect();

    for group in groups {
        let name = group.get("name").and_then(|v| v.as_str()).unwrap_or("");
        // presetName が "unknown"（presetを設定し忘れた配布VRMが多い: 例 Hayase Yuuka は
        // Joy/Angry/Sorrow/Fun/Blink を名前だけで定義）なら、グループ名で解決を試みる。
        // from_any は "joy"/"sorrow"/"fun"/"blink" 等の名称揺れも吸収するので名前一致で拾える。
        // presetName で定義済みの preset は上書きしない（名前だけの方は custom に残す）。
        let preset = explicit_preset(group).or_else(|| {
            ExpressionPreset::from_any(name)
                .filter(|p| !explicit.contains(p) && !out.presets.contains_key(p))
        });

        let binds = group
            .get("binds")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|b| {
                        Some(MorphTargetBind {
                            addressing: MorphAddressing::MeshIndex,
                            target: b.get("mesh")?.as_u64()? as usize,
                            index: b.get("index")?.as_u64()? as usize,
                            weight: (b.get("weight").and_then(|w| w.as_f64()).unwrap_or(100.0)
                                as f32)
                                / 100.0,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        let is_binary = group
            .get("isBinary")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let kind = match preset {
            Some(p) => ExpressionKind::Preset(p),
            None => ExpressionKind::Custom(name.to_string()),
        };

        let expr = Expression {
            kind: kind.clone(),
            morph_target_binds: binds,
            is_binary,
            override_blink: OverrideMode::None,
            override_look_at: OverrideMode::None,
            override_mouth: OverrideMode::None,
        };

        match preset {
            Some(p) => {
                out.presets.insert(p, expr);
            }
            None => {
                out.custom.insert(name.to_string(), expr);
            }
        }
    }

    if out.presets.is_empty() && out.custom.is_empty() {
        return None;
    }
    Some(out)
}

/// システムが自動で動かす（procedural な）表情の種類。他の表情の override で抑制される。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProceduralKind {
    Blink,
    LookAt,
    Mouth,
}

impl ProceduralKind {
    fn of(preset: ExpressionPreset) -> Option<Self> {
        use ExpressionPreset::*;
        match preset {
            Blink | BlinkLeft | BlinkRight => Some(Self::Blink),
            LookUp | LookDown | LookLeft | LookRight => Some(Self::LookAt),
            Aa | Ih | Ou | Ee | Oh => Some(Self::Mouth),
            Happy | Angry | Sad | Relaxed | Surprised | Neutral => None,
        }
    }

    /// `expr` がこの種類に対して持つ override 設定
    fn override_mode(self, expr: &Expression) -> OverrideMode {
        match self {
            Self::Blink => expr.override_blink,
            Self::LookAt => expr.override_look_at,
            Self::Mouth => expr.override_mouth,
        }
    }
}

/// `isBinary` の表情を 1 とみなす境目（これより大きい時だけ 1）
const BINARY_THRESHOLD: f32 = 0.5;

/// 表情 weight 群を VRM 1.0 の規則で最終値にする。
///
/// 1. [0,1] にクランプし、`is_binary` は 0.5 より大きければ 1、それ以外は 0 にスナップ
/// 2. まばたき・視線・口は、同時に効いている別種の表情の override（block / blend）で抑制
///
/// `out` には Expression 1 つあたりに対する最終 weight が入る。
/// MorphTarget への落とし込みは consumer の責務。
pub fn resolve_weights(
    expressions: &Expressions,
    requested: &HashMap<ExpressionPreset, f32>,
) -> HashMap<ExpressionPreset, f32> {
    let active: Vec<(ExpressionPreset, &Expression, f32)> = requested
        .iter()
        .filter_map(|(&preset, &w)| {
            let expr = expressions.get_preset(preset)?;
            let w = w.clamp(0.0, 1.0);
            let w = match expr.is_binary {
                true if w > BINARY_THRESHOLD => 1.0,
                true => 0.0,
                false => w,
            };
            Some((preset, expr, w))
        })
        .collect();

    // 同じ種類どうしの override は無効（仕様）
    let suppression = |kind: ProceduralKind| -> f32 {
        active
            .iter()
            .filter(|(preset, _, w)| *w > 0.0 && ProceduralKind::of(*preset) != Some(kind))
            .map(|(_, expr, w)| match kind.override_mode(expr) {
                OverrideMode::None => 0.0,
                OverrideMode::Block => 1.0,
                OverrideMode::Blend => *w,
            })
            .sum::<f32>()
            .min(1.0)
    };

    active
        .iter()
        .map(|&(preset, expr, w)| {
            let suppressed = ProceduralKind::of(preset).map_or(0.0, suppression);
            // binary は中間値を取れないので、少しでも抑制されたら 0（仕様）
            let factor = if expr.is_binary && suppressed > 0.0 { 0.0 } else { 1.0 - suppressed };
            (preset, w * factor)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn preset_name_round_trip() {
        for preset in [
            ExpressionPreset::Happy,
            ExpressionPreset::Aa,
            ExpressionPreset::BlinkLeft,
            ExpressionPreset::LookUp,
        ] {
            assert_eq!(
                ExpressionPreset::from_any(preset.as_str()),
                Some(preset)
            );
        }
    }

    #[test]
    fn vrm0_aliases_resolve() {
        assert_eq!(ExpressionPreset::from_any("joy"), Some(ExpressionPreset::Happy));
        assert_eq!(ExpressionPreset::from_any("sorrow"), Some(ExpressionPreset::Sad));
        assert_eq!(ExpressionPreset::from_any("fun"), Some(ExpressionPreset::Relaxed));
        assert_eq!(ExpressionPreset::from_any("a"), Some(ExpressionPreset::Aa));
        assert_eq!(ExpressionPreset::from_any("blink_l"), Some(ExpressionPreset::BlinkLeft));
    }

    #[test]
    fn parse_vrm1_minimal() {
        let extensions = json!({
            "VRMC_vrm": {
                "expressions": {
                    "preset": {
                        "happy": {
                            "morphTargetBinds": [
                                {"node": 5, "index": 0, "weight": 1.0}
                            ],
                            "overrideBlink": "block"
                        }
                    }
                }
            }
        });
        let exprs = parse_vrmc_expressions(&extensions).expect("expressions parsed");
        let happy = exprs.get_preset(ExpressionPreset::Happy).expect("happy present");
        assert_eq!(happy.morph_target_binds.len(), 1);
        assert_eq!(happy.morph_target_binds[0].target, 5);
        assert_eq!(happy.morph_target_binds[0].weight, 1.0);
        assert_eq!(happy.morph_target_binds[0].addressing, MorphAddressing::NodeIndex);
        assert_eq!(happy.override_blink, OverrideMode::Block);
    }

    #[test]
    fn parse_vrm0_normalizes_weight() {
        let extensions = json!({
            "VRM": {
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        {
                            "name": "Joy",
                            "presetName": "joy",
                            "binds": [
                                {"mesh": 0, "index": 0, "weight": 100.0}
                            ]
                        }
                    ]
                }
            }
        });
        let exprs = parse_vrm0_blend_shapes(&extensions).expect("vrm0 parsed");
        let happy = exprs.get_preset(ExpressionPreset::Happy).expect("joy → happy");
        assert_eq!(happy.morph_target_binds[0].addressing, MorphAddressing::MeshIndex);
        assert!((happy.morph_target_binds[0].weight - 1.0).abs() < 1e-6);
    }

    #[test]
    fn resolve_weights_binary_snap() {
        let mut exprs = Expressions::default();
        exprs.presets.insert(
            ExpressionPreset::Blink,
            Expression {
                kind: ExpressionKind::Preset(ExpressionPreset::Blink),
                morph_target_binds: vec![],
                is_binary: true,
                override_blink: OverrideMode::None,
                override_look_at: OverrideMode::None,
                override_mouth: OverrideMode::None,
            },
        );

        let mut req = HashMap::new();
        req.insert(ExpressionPreset::Blink, 0.7);
        let out = resolve_weights(&exprs, &req);
        assert_eq!(out[&ExpressionPreset::Blink], 1.0);

        req.insert(ExpressionPreset::Blink, 0.3);
        let out = resolve_weights(&exprs, &req);
        assert_eq!(out[&ExpressionPreset::Blink], 0.0);
    }

    fn vrm0(groups: serde_json::Value) -> Expressions {
        parse_vrm0_blend_shapes(&json!({
            "VRM": { "blendShapeMaster": { "blendShapeGroups": groups } }
        }))
        .expect("vrm0 parsed")
    }

    #[test]
    fn vrm0_group_name_resolves_unset_preset() {
        let exprs = vrm0(json!([
            {"name": "Joy", "presetName": "unknown", "binds": [{"mesh": 0, "index": 3, "weight": 100}]}
        ]));
        assert_eq!(exprs.presets[&ExpressionPreset::Happy].morph_target_binds[0].index, 3);
    }

    #[test]
    fn vrm0_explicit_preset_beats_group_name() {
        let explicit = json!({"name": "まばたき", "presetName": "blink", "binds": [{"mesh": 0, "index": 7, "weight": 100}]});
        let by_name = json!({"name": "Blink", "presetName": "unknown", "binds": [{"mesh": 0, "index": 1, "weight": 100}]});
        // 並び順によらず、正規の preset が残り、名前だけの方は custom に残る
        for groups in [json!([explicit, by_name]), json!([by_name, explicit])] {
            let exprs = vrm0(groups);
            assert_eq!(exprs.presets[&ExpressionPreset::Blink].morph_target_binds[0].index, 7);
            assert_eq!(exprs.get_custom("Blink").expect("custom に残る").morph_target_binds[0].index, 1);
        }
    }

    /// `(preset, isBinary, overrideBlink)` から表情セットを作る
    fn with_override_blink(defs: &[(ExpressionPreset, bool, OverrideMode)]) -> Expressions {
        let mut out = Expressions::default();
        for &(preset, is_binary, override_blink) in defs {
            out.presets.insert(
                preset,
                Expression {
                    kind: ExpressionKind::Preset(preset),
                    morph_target_binds: vec![],
                    is_binary,
                    override_blink,
                    override_look_at: OverrideMode::None,
                    override_mouth: OverrideMode::None,
                },
            );
        }
        out
    }

    fn blink_weight(exprs: &Expressions, req: &[(ExpressionPreset, f32)]) -> f32 {
        resolve_weights(exprs, &req.iter().copied().collect())[&ExpressionPreset::Blink]
    }

    #[test]
    fn override_block_and_blend_suppress_blink() {
        use ExpressionPreset::{Angry, Blink, Happy};
        let block = with_override_blink(&[(Happy, false, OverrideMode::Block), (Blink, false, OverrideMode::None)]);
        assert_eq!(blink_weight(&block, &[(Happy, 0.1), (Blink, 1.0)]), 0.0);
        assert_eq!(blink_weight(&block, &[(Happy, 0.0), (Blink, 1.0)]), 1.0);

        let blend = with_override_blink(&[
            (Happy, false, OverrideMode::Blend),
            (Angry, false, OverrideMode::Blend),
            (Blink, false, OverrideMode::None),
        ]);
        assert!((blink_weight(&blend, &[(Happy, 0.25), (Blink, 0.8)]) - 0.6).abs() < 1e-6);
        // 複数の表情の抑制は足し合わせ、1 で飽和する
        assert!((blink_weight(&blend, &[(Happy, 0.25), (Angry, 0.25), (Blink, 1.0)]) - 0.5).abs() < 1e-6);
        assert_eq!(blink_weight(&blend, &[(Happy, 0.7), (Angry, 0.7), (Blink, 1.0)]), 0.0);
    }

    #[test]
    fn override_follows_binary_output() {
        use ExpressionPreset::{Blink, Happy};
        // 抑制する側が binary: 出力が 0 の間は抑制しない
        let src = with_override_blink(&[(Happy, true, OverrideMode::Block), (Blink, false, OverrideMode::None)]);
        assert_eq!(blink_weight(&src, &[(Happy, 0.5), (Blink, 0.8)]), 0.8);
        assert_eq!(blink_weight(&src, &[(Happy, 0.6), (Blink, 0.8)]), 0.0);
        // 抑制される側が binary: 少しでも抑制されたら 0
        let dst = with_override_blink(&[(Happy, false, OverrideMode::Blend), (Blink, true, OverrideMode::None)]);
        assert_eq!(blink_weight(&dst, &[(Happy, 0.1), (Blink, 1.0)]), 0.0);
    }

    #[test]
    fn override_of_same_kind_is_ignored() {
        use ExpressionPreset::{Blink, BlinkLeft};
        let exprs = with_override_blink(&[(BlinkLeft, false, OverrideMode::Block), (Blink, false, OverrideMode::None)]);
        assert_eq!(blink_weight(&exprs, &[(BlinkLeft, 1.0), (Blink, 1.0)]), 1.0);
    }
}
