pub(crate) const ELICIT_COMPLETE_SUPERTRAITS: &[&str] = &[
    "Serialize",
    "Deserialize",
    "JsonSchema",
    "Elicitation",
    "ElicitIntrospect",
    "ElicitSpec",
    "ElicitPromptTree",
    "ToCodeLiteral",
];

use tracing::instrument;

/// Which of the 8 `ElicitComplete` supertraits a type already implements.
///
/// The three external traits (`Serialize`, `Deserialize`, `JsonSchema`) are the
/// critical ones: the orphan rule prevents us from adding them for external types,
/// so if they are missing the type cannot become `ElicitComplete` without a
/// trenchcoat wrapper.  Our own four traits (`Elicitation`, `ElicitIntrospect`,
/// `ElicitSpec`, `ElicitPromptTree`, `ToCodeLiteral`) can always be implemented
/// for any external type since the traits are defined in our crate.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TraitPrereqs {
    // ── External traits (orphan rule blocks us from adding these) ──
    pub serialize: bool,
    pub deserialize: bool,
    pub json_schema: bool,
    // ── Our own traits (we can always add these for external types) ──
    pub elicitation_trait: bool,
    pub elicit_introspect: bool,
    pub elicit_spec: bool,
    pub elicit_prompt_tree: bool,
    pub to_code_literal: bool,
}

impl TraitPrereqs {
    /// Merge another set of prereqs into this one (logical OR on every field).
    #[instrument(skip(self, other))]
    pub fn merge(&mut self, other: &TraitPrereqs) {
        self.serialize |= other.serialize;
        self.deserialize |= other.deserialize;
        self.json_schema |= other.json_schema;
        self.elicitation_trait |= other.elicitation_trait;
        self.elicit_introspect |= other.elicit_introspect;
        self.elicit_spec |= other.elicit_spec;
        self.elicit_prompt_tree |= other.elicit_prompt_tree;
        self.to_code_literal |= other.to_code_literal;
    }

    /// True when `Serialize + Deserialize + JsonSchema` are all satisfied —
    /// the three traits we cannot add ourselves for external types.
    #[instrument(skip(self))]
    pub fn can_be_direct(&self) -> bool {
        self.serialize && self.deserialize && self.json_schema
    }

    /// Short names of our five elicitation-owned traits that are still missing.
    #[instrument(skip(self))]
    pub fn missing_our_traits(&self) -> Vec<&'static str> {
        let mut missing = Vec::new();
        if !self.elicitation_trait {
            missing.push("Elicitation");
        }
        if !self.elicit_introspect {
            missing.push("ElicitIntrospect");
        }
        if !self.elicit_spec {
            missing.push("ElicitSpec");
        }
        if !self.elicit_prompt_tree {
            missing.push("ElicitPromptTree");
        }
        if !self.to_code_literal {
            missing.push("ToCodeLiteral");
        }
        missing
    }

    /// True when all five elicitation-owned support traits are present.
    #[instrument(skip(self))]
    pub fn our_traits_complete(&self) -> bool {
        self.missing_our_traits().is_empty()
    }

    /// Short names of the external traits that are still missing.
    #[instrument(skip(self))]
    pub fn external_blockers(&self) -> Vec<&'static str> {
        let mut b = Vec::new();
        if !self.serialize {
            b.push("Serialize");
        }
        if !self.deserialize {
            b.push("Deserialize");
        }
        if !self.json_schema {
            b.push("JsonSchema");
        }
        b
    }

    /// External traits that are absent, annotated for the gaps report.
    #[instrument(skip(self))]
    pub fn external_blockers_absent(&self) -> Vec<String> {
        let mut b = Vec::new();
        if !self.serialize {
            b.push("Serialize(absent)".to_string());
        }
        if !self.deserialize {
            b.push("Deserialize(absent)".to_string());
        }
        if !self.json_schema {
            b.push("JsonSchema(absent)".to_string());
        }
        b
    }
}

/// How the reference workspace currently depends on an upstream crate.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DepBuildConfig {
    /// Exact upstream features enabled by the workspace dependency declaration.
    pub activated_features: Vec<String>,
    /// Whether the workspace leaves the dependency's default feature set enabled.
    pub uses_default_features: bool,
}

/// Per-type feature probe result used for actionable impl-gap reporting.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TypeFeatureProbe {
    /// Cargo package whose feature namespace should be used for unlock guidance.
    pub feature_crate: String,
    /// Candidate features that are available upstream but not active here.
    pub candidate_unlock_features: Vec<String>,
    /// Trait prereqs observed when probing the report crate with candidate features enabled.
    pub probed_prereqs: Option<TraitPrereqs>,
}
