//! ボーン名の対応表（解剖学名 / VRM / Mixamo・RPM / Rigify・Blender）
//!
//! 名前の対応はここだけで管理する。どの体系の名前からでも、他の体系の名前を引ける。

/// Mixamo が書き出すジョイント名の接頭辞
const MIXAMO_PREFIX: &str = "mixamorig:";

/// `mixamorig:` を外した名前
pub(crate) fn strip_rig_prefix(name: &str) -> &str {
    name.strip_prefix(MIXAMO_PREFIX).unwrap_or(name)
}

/// 同じ部位を指す名前の組。先頭が解剖学名で、前にあるものを優先する。
const SYNONYMS: &[&[&str]] = &[
    // 体幹
    &["Pelvis", "hips", "Hips"],
    &["L5", "spine", "Spine"],
    &["L3", "spine.001", "Spine.001"],
    &["T10", "spine.002", "Spine.002"],
    &["T6", "chest", "Spine1", "spine.003", "Spine.003"],
    &["T1", "upperChest", "Spine2", "spine.004", "Spine.004"],
    &["C4", "neck", "Neck", "spine.005", "Spine.005"],
    &["C2", "spine.006", "Spine.006"],
    &["Head", "head"],
    &["Jaw", "jaw"],
    // 左
    &["Clavicle_L", "leftShoulder", "LeftShoulder", "shoulder.L", "Shoulder.L"],
    &["UpperArm_L", "leftUpperArm", "LeftArm", "upper_arm.L", "UpperArm.L"],
    &["Radius_L", "leftLowerArm", "LeftForeArm", "forearm.L", "LowerArm.L"],
    &["Hand_L", "leftHand", "LeftHand", "hand.L", "Hand.L"],
    &["Femur_L", "leftUpperLeg", "LeftUpLeg", "thigh.L", "UpperLeg.L"],
    &["Tibia_L", "leftLowerLeg", "LeftLeg", "shin.L", "LowerLeg.L"],
    &["Foot_L", "leftFoot", "LeftFoot", "foot.L", "Foot.L"],
    &["MT_Hallux_L", "leftToes", "LeftToeBase", "toe.L", "Toes.L"],
    &["MC_Thumb_L", "leftThumbMetacarpal", "LeftHandThumb1", "thumb.01.L"],
    &["PP_Thumb_L", "leftThumbProximal", "LeftHandThumb2", "thumb.02.L"],
    &["DP_Thumb_L", "leftThumbDistal", "LeftHandThumb3", "thumb.03.L"],
    &["PP_Index_L", "leftIndexProximal", "LeftHandIndex1", "f_index.01.L"],
    &["MP_Index_L", "leftIndexIntermediate", "LeftHandIndex2", "f_index.02.L"],
    &["DP_Index_L", "leftIndexDistal", "LeftHandIndex3", "f_index.03.L"],
    &["PP_Middle_L", "leftMiddleProximal", "LeftHandMiddle1", "f_middle.01.L"],
    &["MP_Middle_L", "leftMiddleIntermediate", "LeftHandMiddle2", "f_middle.02.L"],
    &["DP_Middle_L", "leftMiddleDistal", "LeftHandMiddle3", "f_middle.03.L"],
    &["PP_Ring_L", "leftRingProximal", "LeftHandRing1", "f_ring.01.L"],
    &["MP_Ring_L", "leftRingIntermediate", "LeftHandRing2", "f_ring.02.L"],
    &["DP_Ring_L", "leftRingDistal", "LeftHandRing3", "f_ring.03.L"],
    &["PP_Pinky_L", "leftLittleProximal", "LeftHandPinky1", "f_pinky.01.L"],
    &["MP_Pinky_L", "leftLittleIntermediate", "LeftHandPinky2", "f_pinky.02.L"],
    &["DP_Pinky_L", "leftLittleDistal", "LeftHandPinky3", "f_pinky.03.L"],
    // 右
    &["Clavicle_R", "rightShoulder", "RightShoulder", "shoulder.R", "Shoulder.R"],
    &["UpperArm_R", "rightUpperArm", "RightArm", "upper_arm.R", "UpperArm.R"],
    &["Radius_R", "rightLowerArm", "RightForeArm", "forearm.R", "LowerArm.R"],
    &["Hand_R", "rightHand", "RightHand", "hand.R", "Hand.R"],
    &["Femur_R", "rightUpperLeg", "RightUpLeg", "thigh.R", "UpperLeg.R"],
    &["Tibia_R", "rightLowerLeg", "RightLeg", "shin.R", "LowerLeg.R"],
    &["Foot_R", "rightFoot", "RightFoot", "foot.R", "Foot.R"],
    &["MT_Hallux_R", "rightToes", "RightToeBase", "toe.R", "Toes.R"],
    &["MC_Thumb_R", "rightThumbMetacarpal", "RightHandThumb1", "thumb.01.R"],
    &["PP_Thumb_R", "rightThumbProximal", "RightHandThumb2", "thumb.02.R"],
    &["DP_Thumb_R", "rightThumbDistal", "RightHandThumb3", "thumb.03.R"],
    &["PP_Index_R", "rightIndexProximal", "RightHandIndex1", "f_index.01.R"],
    &["MP_Index_R", "rightIndexIntermediate", "RightHandIndex2", "f_index.02.R"],
    &["DP_Index_R", "rightIndexDistal", "RightHandIndex3", "f_index.03.R"],
    &["PP_Middle_R", "rightMiddleProximal", "RightHandMiddle1", "f_middle.01.R"],
    &["MP_Middle_R", "rightMiddleIntermediate", "RightHandMiddle2", "f_middle.02.R"],
    &["DP_Middle_R", "rightMiddleDistal", "RightHandMiddle3", "f_middle.03.R"],
    &["PP_Ring_R", "rightRingProximal", "RightHandRing1", "f_ring.01.R"],
    &["MP_Ring_R", "rightRingIntermediate", "RightHandRing2", "f_ring.02.R"],
    &["DP_Ring_R", "rightRingDistal", "RightHandRing3", "f_ring.03.R"],
    &["PP_Pinky_R", "rightLittleProximal", "RightHandPinky1", "f_pinky.01.R"],
    &["MP_Pinky_R", "rightLittleIntermediate", "RightHandPinky2", "f_pinky.02.R"],
    &["DP_Pinky_R", "rightLittleDistal", "RightHandPinky3", "f_pinky.03.R"],
];

/// 解剖学モデルに相当する骨が無いジョイントと、代わりに頂点を付ける骨
const SKIN_SUBSTITUTES: &[(&str, &str)] = &[
    ("Hand_L", "Radius_L"),
    ("Hand_R", "Radius_R"),
    ("Foot_L", "Tibia_L"),
    ("Foot_R", "Tibia_R"),
    ("heel.02.L", "Tibia_L"),
    ("heel.02.R", "Tibia_R"),
    ("pelvis.L", "Femur_L"),
    ("pelvis.R", "Femur_R"),
    ("Chest", "T1"),
    ("leftEye", "Head"),
    ("rightEye", "Head"),
    ("LeftEye", "Head"),
    ("RightEye", "Head"),
];

/// `name` と同じ部位を指す名前の組（`name` 自身と解剖学名を含む）
pub(crate) fn synonyms(name: &str) -> &'static [&'static str] {
    let name = strip_rig_prefix(name);
    SYNONYMS.iter().copied().find(|group| group.contains(&name)).unwrap_or(&[])
}

/// 相当する骨が無い時に、頂点を代わりに付ける骨の解剖学名
pub(crate) fn skin_substitute(name: &str) -> Option<&'static str> {
    let name = synonyms(name).first().copied().unwrap_or(strip_rig_prefix(name));
    SKIN_SUBSTITUTES.iter().find(|(from, _)| *from == name).map(|(_, to)| *to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_each_name_belongs_to_one_group() {
        let mut seen = std::collections::HashSet::new();
        for name in SYNONYMS.iter().copied().flatten() {
            assert!(seen.insert(name), "{name} が複数の組にある");
        }
    }
}
