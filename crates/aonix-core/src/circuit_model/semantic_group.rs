//! Semantic groups of a circuit (buses, operands, flags, …).
//!
//! A [`SemanticGroup`] is a declarative grouping of ports or signals. It
//! is **not** a logical operation and introduces **no** new primitive: it
//! only labels how a set of one-bit wires is read by the simulator,
//! verifier, visualizer and human/AI translators (see
//! `docs/formatos/aoncir/24-etiquetas-semanticas.md`).
//!
//! The kind of a group is a **closed enum** ([`SemanticGroupKind`]),
//! mirroring the catalog of `docs/24` §6. Free strings are never the
//! internal source of truth.
//!
//! Consistency rules (member existence, `width` correctness,
//! `bit_position` mandatory/unique/contiguous, tag/kind compatibility)
//! remain the responsibility of the document-level validator
//! (`crate::format::aoncir::validate`). This module only models the data.

use std::collections::BTreeMap;

use crate::circuit_model::error::{AonixError, AonixResult};
use crate::circuit_model::port::{Port, SemanticTag, validate_snake_case_identifier};
use crate::circuit_model::signal::{Signal, SignalIdentifier};

/// Identifier of a semantic group. Same lexical convention as the other
/// AONIX identifiers: snake_case, starts with a lowercase letter,
/// `[a-z][a-z0-9_]*`, non-empty.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SemanticGroupIdentifier(String);

impl SemanticGroupIdentifier {
    /// Constructs a [`SemanticGroupIdentifier`] validating snake_case syntax.
    pub fn new(identifier: impl Into<String>) -> AonixResult<Self> {
        let identifier = identifier.into();
        validate_snake_case_identifier(&identifier)?;
        Ok(Self(identifier))
    }

    /// Returns the underlying string representation.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Name of a member of a semantic group. The member references either a
/// port or an internal signal by name; whether it resolves to a port or a
/// signal, and whether it exists at all, is decided by the document-level
/// validator, not by this type. Same snake_case convention.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SemanticGroupMember(String);

impl SemanticGroupMember {
    /// Constructs a [`SemanticGroupMember`] validating snake_case syntax.
    pub fn new(name: impl Into<String>) -> AonixResult<Self> {
        let name = name.into();
        validate_snake_case_identifier(&name)?;
        Ok(Self(name))
    }

    /// Returns the underlying string representation.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Closed catalog of semantic group kinds, version 1.0.0.
///
/// Mirrors `docs/formatos/aoncir/24-etiquetas-semanticas.md` §6. Adding a kind is an
/// audited change of the catalog. **Not extensible by external code.**
/// This enum carries no logical behavior and is unrelated to
/// [`crate::circuit_model::GateKind`]; a semantic group never introduces
/// a gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticGroupKind {
    Bus,
    AddressBus,
    DataBus,
    SelectBus,
    ControlBus,
    Operand,
    Flags,
    InstructionBus,
}

impl SemanticGroupKind {
    /// Returns the canonical snake_case name used in the `.aoncir` syntax.
    pub fn canonical_name(self) -> &'static str {
        match self {
            SemanticGroupKind::Bus => "bus",
            SemanticGroupKind::AddressBus => "address_bus",
            SemanticGroupKind::DataBus => "data_bus",
            SemanticGroupKind::SelectBus => "select_bus",
            SemanticGroupKind::ControlBus => "control_bus",
            SemanticGroupKind::Operand => "operand",
            SemanticGroupKind::Flags => "flags",
            SemanticGroupKind::InstructionBus => "instruction_bus",
        }
    }

    /// Parses a canonical group-kind name into a [`SemanticGroupKind`].
    ///
    /// Returns [`AonixError::UnknownGroupKind`] for any name outside the
    /// closed catalog. The `group` field of the error is filled by the
    /// caller, which knows the offending group's identifier.
    pub fn from_canonical_name(group: &str, name: &str) -> AonixResult<Self> {
        Ok(match name {
            "bus" => SemanticGroupKind::Bus,
            "address_bus" => SemanticGroupKind::AddressBus,
            "data_bus" => SemanticGroupKind::DataBus,
            "select_bus" => SemanticGroupKind::SelectBus,
            "control_bus" => SemanticGroupKind::ControlBus,
            "operand" => SemanticGroupKind::Operand,
            "flags" => SemanticGroupKind::Flags,
            "instruction_bus" => SemanticGroupKind::InstructionBus,
            other => {
                return Err(AonixError::UnknownGroupKind {
                    group: group.to_string(),
                    kind: other.to_string(),
                });
            }
        })
    }

    /// Whether a member tagged `tag` may belong to a group of this kind (table
    /// of `docs/formatos/aoncir/24-etiquetas-semanticas.md` §C.3).
    pub fn accepts(self, tag: SemanticTag) -> bool {
        use SemanticTag as Tag;
        match self {
            Self::Bus => matches!(
                tag,
                Tag::DataBit | Tag::OperandBit | Tag::SumBit | Tag::DifferenceBit
            ),
            Self::AddressBus | Self::DataBus => tag == Tag::DataBit,
            Self::SelectBus => tag == Tag::Select,
            Self::InstructionBus => matches!(
                tag,
                Tag::OpcodeBit | Tag::RegisterIndexBit | Tag::ImmediateBit
            ),
            Self::Operand => tag == Tag::OperandBit,
            Self::ControlBus => matches!(
                tag,
                Tag::ControlSignal
                    | Tag::Clock
                    | Tag::Reset
                    | Tag::Enable
                    | Tag::WriteEnable
                    | Tag::ReadEnable
            ),
            Self::Flags => matches!(
                tag,
                Tag::ZeroFlag
                    | Tag::CarryFlag
                    | Tag::OverflowFlag
                    | Tag::NegativeFlag
                    | Tag::ParityFlag
                    | Tag::EqualFlag
                    | Tag::GreaterFlag
                    | Tag::LessFlag
            ),
        }
    }

    /// Whether this kind imposes a bit order on its members (in which case
    /// `bit_position` is mandatory, unique, and contiguous from 0,
    /// LSB-first; see `docs/24` §U.7).
    pub fn is_ordered(self) -> bool {
        matches!(
            self,
            SemanticGroupKind::Bus
                | SemanticGroupKind::AddressBus
                | SemanticGroupKind::DataBus
                | SemanticGroupKind::SelectBus
                | SemanticGroupKind::Operand
                | SemanticGroupKind::InstructionBus
        )
    }

    /// The first level whose tasks may declare a group of this kind.
    pub fn first_level(self) -> u32 {
        match self {
            Self::AddressBus => 12,
            Self::InstructionBus => 13,
            _ => 0,
        }
    }
}

/// A semantic group declared in `[[semantic_groups]]`.
///
/// Holds the canonical truth of the group: identifier, kind, members (in
/// declared order) and width. Equality and ordering follow the natural
/// field order. The validator guarantees `width as usize ==
/// members.len()` and member existence before a `Circuit` is built; this
/// struct does not re-validate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticGroup {
    pub identifier: SemanticGroupIdentifier,
    pub kind: SemanticGroupKind,
    pub members: Vec<SemanticGroupMember>,
    pub width: u32,
}

impl SemanticGroup {
    /// Convenience constructor with explicit fields.
    pub fn new(
        identifier: SemanticGroupIdentifier,
        kind: SemanticGroupKind,
        members: Vec<SemanticGroupMember>,
        width: u32,
    ) -> Self {
        Self {
            identifier,
            kind,
            members,
            width,
        }
    }
}

/// Checks the groups against the ports and signals they describe: rules A1,
/// A3–A7, B1 and B2 of `docs/formatos/aoncir/21-sintaxis.md`. Rule A2, the
/// closed set of kinds, is already enforced by [`SemanticGroupKind`].
///
/// Called by [`crate::circuit_model::CircuitBuilder::finish`], so it holds for
/// every circuit, whether it comes from a file, an action or the optimizer.
pub(crate) fn validate_groups(
    inputs: &[Port],
    outputs: &[Port],
    signals: &BTreeMap<SignalIdentifier, Signal>,
    groups: &[SemanticGroup],
) -> AonixResult<()> {
    let ports = || inputs.iter().chain(outputs);
    // name -> (tag, bit_position). Only ports carry a bit_position.
    let members: BTreeMap<&str, (Option<SemanticTag>, Option<u32>)> = ports()
        .map(|port| {
            let info = (port.semantic_tag, port.bit_position);
            (port.identifier.as_str(), info)
        })
        .chain(
            signals
                .values()
                .map(|signal| (signal.identifier.as_str(), (signal.semantic_tag, None))),
        )
        .collect();

    let mut declared = BTreeMap::new();
    for group in groups {
        let id = group.identifier.as_str();
        if declared.insert(id, group.kind).is_some() {
            return Err(AonixError::DuplicateIdentifier {
                identifier: id.to_string(),
                scope: "semantic_groups",
            });
        }
        if group.width as usize != group.members.len() {
            return Err(AonixError::GroupWidthMismatch {
                group: id.to_string(),
                declared: group.width,
                actual: group.members.len(),
            });
        }

        let mut positions = Vec::new();
        for member in &group.members {
            let Some(&(_, bit_position)) = members.get(member.as_str()) else {
                return Err(AonixError::GroupMemberNotFound {
                    group: id.to_string(),
                    member: member.as_str().to_string(),
                });
            };
            if group.kind.is_ordered() {
                let Some(position) = bit_position else {
                    return Err(AonixError::MissingBitPosition {
                        group: id.to_string(),
                        member: member.as_str().to_string(),
                    });
                };
                positions.push(position);
            }
        }
        // Ordered groups use exactly the positions 0..width, 0 being the LSB.
        positions.sort_unstable();
        if let Some(pair) = positions.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(AonixError::DuplicateBitPosition {
                group: id.to_string(),
                position: pair[0],
            });
        }
        if positions
            .iter()
            .enumerate()
            .any(|(index, &position)| position as usize != index)
        {
            return Err(AonixError::NonContiguousBitPosition {
                group: id.to_string(),
                detail: format!(
                    "expected contiguous 0..{}, found set {positions:?}",
                    group.width
                ),
            });
        }
    }

    let references = ports()
        .map(|port| (port.identifier.as_str(), &port.group))
        .chain(
            signals
                .values()
                .map(|signal| (signal.identifier.as_str(), &signal.group)),
        );
    for (referenced_by, group) in references {
        if let Some(group) = group
            && !declared.contains_key(group.as_str())
        {
            return Err(AonixError::UndeclaredGroupReference {
                referenced_by: referenced_by.to_string(),
                group: group.as_str().to_string(),
            });
        }
    }

    // An untagged member has a generic role and fits any group.
    for group in groups {
        for member in &group.members {
            if let Some(&(Some(tag), _)) = members.get(member.as_str())
                && !group.kind.accepts(tag)
            {
                return Err(AonixError::GroupTagInconsistency {
                    group: group.identifier.as_str().to_string(),
                    member: member.as_str().to_string(),
                    tag: tag.canonical_name().to_string(),
                    group_kind: group.kind.canonical_name().to_string(),
                });
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_compatibility_bus_accepts_data_and_operand() {
        let bus = SemanticGroupKind::Bus;
        assert!(bus.accepts(SemanticTag::DataBit));
        assert!(bus.accepts(SemanticTag::OperandBit));
        assert!(bus.accepts(SemanticTag::SumBit));
        assert!(!bus.accepts(SemanticTag::Select));
    }

    #[test]
    fn tag_compatibility_select_bus_only_select() {
        assert!(SemanticGroupKind::SelectBus.accepts(SemanticTag::Select));
        assert!(!SemanticGroupKind::SelectBus.accepts(SemanticTag::DataBit));
    }

    #[test]
    fn tag_compatibility_flags_only_category_three() {
        let flags = SemanticGroupKind::Flags;
        assert!(flags.accepts(SemanticTag::ZeroFlag));
        assert!(flags.accepts(SemanticTag::CarryFlag));
        assert!(!flags.accepts(SemanticTag::DataBit));
    }

    #[test]
    fn group_identifier_accepts_snake_case() {
        let id = SemanticGroupIdentifier::new("operand_bus").expect("valid");
        assert_eq!(id.as_str(), "operand_bus");
    }

    #[test]
    fn group_identifier_rejects_empty() {
        assert!(matches!(
            SemanticGroupIdentifier::new(""),
            Err(AonixError::InvalidIdentifierSyntax { .. })
        ));
    }

    #[test]
    fn group_member_accepts_snake_case() {
        let member = SemanticGroupMember::new("operand_bit_zero").expect("valid");
        assert_eq!(member.as_str(), "operand_bit_zero");
    }

    #[test]
    fn group_member_rejects_dash() {
        assert!(matches!(
            SemanticGroupMember::new("operand-bit"),
            Err(AonixError::InvalidIdentifierSyntax { .. })
        ));
    }

    #[test]
    fn group_kind_round_trips_through_canonical_name() {
        let kinds = [
            SemanticGroupKind::Bus,
            SemanticGroupKind::AddressBus,
            SemanticGroupKind::DataBus,
            SemanticGroupKind::SelectBus,
            SemanticGroupKind::ControlBus,
            SemanticGroupKind::Operand,
            SemanticGroupKind::Flags,
        ];
        for kind in kinds {
            let name = kind.canonical_name();
            let parsed =
                SemanticGroupKind::from_canonical_name("some_group", name).expect("round trip");
            assert_eq!(parsed, kind);
        }
    }

    #[test]
    fn group_kind_rejects_unknown_with_group_in_error() {
        match SemanticGroupKind::from_canonical_name("operand_bus", "megabus") {
            Err(AonixError::UnknownGroupKind { group, kind }) => {
                assert_eq!(group, "operand_bus");
                assert_eq!(kind, "megabus");
            }
            other => panic!("expected UnknownGroupKind, got {other:?}"),
        }
    }

    #[test]
    fn ordered_kinds_match_doc24_set() {
        assert!(SemanticGroupKind::Bus.is_ordered());
        assert!(SemanticGroupKind::AddressBus.is_ordered());
        assert!(SemanticGroupKind::DataBus.is_ordered());
        assert!(SemanticGroupKind::SelectBus.is_ordered());
        assert!(SemanticGroupKind::Operand.is_ordered());
        assert!(!SemanticGroupKind::ControlBus.is_ordered());
        assert!(!SemanticGroupKind::Flags.is_ordered());
    }

    #[test]
    fn semantic_group_constructor_preserves_fields() {
        let group = SemanticGroup::new(
            SemanticGroupIdentifier::new("operand_bus").expect("valid"),
            SemanticGroupKind::Operand,
            vec![
                SemanticGroupMember::new("operand_bit_zero").expect("valid"),
                SemanticGroupMember::new("operand_bit_one").expect("valid"),
            ],
            2,
        );
        assert_eq!(group.identifier.as_str(), "operand_bus");
        assert_eq!(group.kind, SemanticGroupKind::Operand);
        assert_eq!(group.members.len(), 2);
        assert_eq!(group.width, 2);
    }
}
