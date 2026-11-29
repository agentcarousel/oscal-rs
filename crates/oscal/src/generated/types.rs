// @generated — do not edit by hand.
// Run `cargo run -p oscal-metaschema-gen` to regenerate.

//!Generated OSCAL types for the `types` model. Do not edit by hand.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    unused_imports,
    unused_mut,
    unreachable_code,
    dead_code
)]
use serde::{Deserialize, Serialize};
/// Error returned when a required field was not set before calling `build()`.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum BuildError {
    #[error("missing required field: {0}")]
    MissingField(&'static str),
}
///Used by the assessment plan and POA&M to import information about the system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ImportSsp {
    ///A resolvable URL reference to the system security plan for the system being assessed.
    pub href: crate::primitives::UriReference,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ImportSsp`].

Construct via [`ImportSsp::builder()`], chain setters, then call [`ImportSspBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ImportSspBuilder {
    href: Option<crate::primitives::UriReference>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ImportSspBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            href: None,
            remarks: None,
        }
    }
}
impl Default for ImportSspBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ImportSspBuilder {
    ///Set the `href` field.
    pub fn href(mut self, v: impl Into<crate::primitives::UriReference>) -> Self {
        self.href = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ImportSsp`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ImportSsp, BuildError> {
        let href = self.href.ok_or(BuildError::MissingField("href"))?;
        Ok(ImportSsp {
            href,
            remarks: self.remarks,
        })
    }
}
impl ImportSsp {
    /// Return a new builder for this type.
    pub fn builder() -> ImportSspBuilder {
        ImportSspBuilder::new()
    }
}
///A local definition of a control objective for this assessment. Uses catalog syntax for control objective and assessment actions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct LocalObjective {
    ///
    pub control_id: String,
    ///A human-readable description of this control objective.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default)]
    pub parts: Vec<Part>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`LocalObjective`].

Construct via [`LocalObjective::builder()`], chain setters, then call [`LocalObjectiveBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct LocalObjectiveBuilder {
    control_id: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    parts: Vec<Part>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl LocalObjectiveBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            control_id: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            parts: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for LocalObjectiveBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl LocalObjectiveBuilder {
    ///Set the `control-id` field.
    pub fn control_id(mut self, v: impl Into<String>) -> Self {
        self.control_id = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `parts` collection.
    pub fn parts(mut self, v: impl Into<Part>) -> Self {
        self.parts.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`LocalObjective`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<LocalObjective, BuildError> {
        let control_id = self
            .control_id
            .ok_or(BuildError::MissingField("control-id"))?;
        Ok(LocalObjective {
            control_id,
            description: self.description,
            props: self.props,
            links: self.links,
            parts: self.parts,
            remarks: self.remarks,
        })
    }
}
impl LocalObjective {
    /// Return a new builder for this type.
    pub fn builder() -> LocalObjectiveBuilder {
        LocalObjectiveBuilder::new()
    }
}
///A local definition of a control objective. Uses catalog syntax for control objective and assessment activities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentMethod {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this assessment method elsewhere in this or other OSCAL instances. The locally defined UUID of the assessment method can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///A human-readable description of this assessment method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    pub assessment_part: AssessmentPart,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AssessmentMethod`].

Construct via [`AssessmentMethod::builder()`], chain setters, then call [`AssessmentMethodBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentMethodBuilder {
    uuid: Option<uuid::Uuid>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    assessment_part: Option<AssessmentPart>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AssessmentMethodBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            assessment_part: None,
            remarks: None,
        }
    }
}
impl Default for AssessmentMethodBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentMethodBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `assessment-part` field.
    pub fn assessment_part(mut self, v: impl Into<AssessmentPart>) -> Self {
        self.assessment_part = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentMethod`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentMethod, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let assessment_part = self
            .assessment_part
            .ok_or(BuildError::MissingField("assessment-part"))?;
        Ok(AssessmentMethod {
            uuid,
            description: self.description,
            props: self.props,
            links: self.links,
            assessment_part,
            remarks: self.remarks,
        })
    }
}
impl AssessmentMethod {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentMethodBuilder {
        AssessmentMethodBuilder::new()
    }
}
///Identifies an individual step in a series of steps related to an activity, such as an assessment test or examination procedure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Step {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this step elsewhere in this or other OSCAL instances. The locally defined UUID of the step (in a series of steps) can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The title for this step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///A human-readable description of this step.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviewed_controls: Option<ReviewedControls>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Step`].

Construct via [`Step::builder()`], chain setters, then call [`StepBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct StepBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    reviewed_controls: Option<ReviewedControls>,
    responsible_roles: Vec<ResponsibleRole>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl StepBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            reviewed_controls: None,
            responsible_roles: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for StepBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl StepBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `reviewed-controls` field.
    pub fn reviewed_controls(mut self, v: impl Into<ReviewedControls>) -> Self {
        self.reviewed_controls = Some(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Step`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Step, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(Step {
            uuid,
            title: self.title,
            description,
            props: self.props,
            links: self.links,
            reviewed_controls: self.reviewed_controls,
            responsible_roles: self.responsible_roles,
            remarks: self.remarks,
        })
    }
}
impl Step {
    /// Return a new builder for this type.
    pub fn builder() -> StepBuilder {
        StepBuilder::new()
    }
}
///Identifies an assessment or related process that can be performed. In the assessment plan, this is an intended activity which may be associated with an assessment task. In the assessment results, this an activity that was actually performed as part of an assessment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Activity {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this assessment activity elsewhere in this or other OSCAL instances. The locally defined UUID of the activity can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The title for this included activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///A human-readable description of this included activity.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///Identifies an individual step in a series of steps related to an activity, such as an assessment test or examination procedure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_controls: Option<ReviewedControls>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Activity`].

Construct via [`Activity::builder()`], chain setters, then call [`ActivityBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ActivityBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    steps: Vec<Step>,
    related_controls: Option<ReviewedControls>,
    responsible_roles: Vec<ResponsibleRole>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ActivityBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            steps: Vec::new(),
            related_controls: None,
            responsible_roles: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ActivityBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ActivityBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `steps` collection.
    pub fn steps(mut self, v: impl Into<Step>) -> Self {
        self.steps.push(v.into());
        self
    }
    ///Set the `related-controls` field.
    pub fn related_controls(mut self, v: impl Into<ReviewedControls>) -> Self {
        self.related_controls = Some(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Activity`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Activity, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(Activity {
            uuid,
            title: self.title,
            description,
            props: self.props,
            links: self.links,
            steps: self.steps,
            related_controls: self.related_controls,
            responsible_roles: self.responsible_roles,
            remarks: self.remarks,
        })
    }
}
impl Activity {
    /// Return a new builder for this type.
    pub fn builder() -> ActivityBuilder {
        ActivityBuilder::new()
    }
}
///The task is intended to occur on the specified date.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct OnDate {
    ///The task must occur on the specified date.
    pub date: chrono::DateTime<chrono::Utc>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`OnDate`].

Construct via [`OnDate::builder()`], chain setters, then call [`OnDateBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct OnDateBuilder {
    date: Option<chrono::DateTime<chrono::Utc>>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl OnDateBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            date: None,
            remarks: None,
        }
    }
}
impl Default for OnDateBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl OnDateBuilder {
    ///Set the `date` field.
    pub fn date(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.date = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`OnDate`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<OnDate, BuildError> {
        let date = self.date.ok_or(BuildError::MissingField("date"))?;
        Ok(OnDate {
            date,
            remarks: self.remarks,
        })
    }
}
impl OnDate {
    /// Return a new builder for this type.
    pub fn builder() -> OnDateBuilder {
        OnDateBuilder::new()
    }
}
///The task is intended to occur within the specified date range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct WithinDateRange {
    ///The task must occur on or after the specified date.
    pub start: chrono::DateTime<chrono::Utc>,
    ///The task must occur on or before the specified date.
    pub end: chrono::DateTime<chrono::Utc>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`WithinDateRange`].

Construct via [`WithinDateRange::builder()`], chain setters, then call [`WithinDateRangeBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct WithinDateRangeBuilder {
    start: Option<chrono::DateTime<chrono::Utc>>,
    end: Option<chrono::DateTime<chrono::Utc>>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl WithinDateRangeBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            start: None,
            end: None,
            remarks: None,
        }
    }
}
impl Default for WithinDateRangeBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl WithinDateRangeBuilder {
    ///Set the `start` field.
    pub fn start(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.start = Some(v.into());
        self
    }
    ///Set the `end` field.
    pub fn end(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.end = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`WithinDateRange`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<WithinDateRange, BuildError> {
        let start = self.start.ok_or(BuildError::MissingField("start"))?;
        let end = self.end.ok_or(BuildError::MissingField("end"))?;
        Ok(WithinDateRange {
            start,
            end,
            remarks: self.remarks,
        })
    }
}
impl WithinDateRange {
    /// Return a new builder for this type.
    pub fn builder() -> WithinDateRangeBuilder {
        WithinDateRangeBuilder::new()
    }
}
///The task is intended to occur at the specified frequency.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AtFrequency {
    ///The task must occur after the specified period has elapsed.
    pub period: u64,
    ///The unit of time for the period.
    pub unit: String,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AtFrequency`].

Construct via [`AtFrequency::builder()`], chain setters, then call [`AtFrequencyBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AtFrequencyBuilder {
    period: Option<u64>,
    unit: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AtFrequencyBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            period: None,
            unit: None,
            remarks: None,
        }
    }
}
impl Default for AtFrequencyBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AtFrequencyBuilder {
    ///Set the `period` field.
    pub fn period(mut self, v: impl Into<u64>) -> Self {
        self.period = Some(v.into());
        self
    }
    ///Set the `unit` field.
    pub fn unit(mut self, v: impl Into<String>) -> Self {
        self.unit = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AtFrequency`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AtFrequency, BuildError> {
        let period = self.period.ok_or(BuildError::MissingField("period"))?;
        let unit = self.unit.ok_or(BuildError::MissingField("unit"))?;
        Ok(AtFrequency {
            period,
            unit,
            remarks: self.remarks,
        })
    }
}
impl AtFrequency {
    /// Return a new builder for this type.
    pub fn builder() -> AtFrequencyBuilder {
        AtFrequencyBuilder::new()
    }
}
///The timing under which the task is intended to occur.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Timing {
    ///The task is intended to occur on the specified date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_date: Option<OnDate>,
    ///The task is intended to occur within the specified date range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub within_date_range: Option<WithinDateRange>,
    ///The task is intended to occur at the specified frequency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_frequency: Option<AtFrequency>,
}
/**Builder for [`Timing`].

Construct via [`Timing::builder()`], chain setters, then call [`TimingBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct TimingBuilder {
    on_date: Option<OnDate>,
    within_date_range: Option<WithinDateRange>,
    at_frequency: Option<AtFrequency>,
}
impl TimingBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            on_date: None,
            within_date_range: None,
            at_frequency: None,
        }
    }
}
impl Default for TimingBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl TimingBuilder {
    ///Set the `on-date` field.
    pub fn on_date(mut self, v: impl Into<OnDate>) -> Self {
        self.on_date = Some(v.into());
        self
    }
    ///Set the `within-date-range` field.
    pub fn within_date_range(mut self, v: impl Into<WithinDateRange>) -> Self {
        self.within_date_range = Some(v.into());
        self
    }
    ///Set the `at-frequency` field.
    pub fn at_frequency(mut self, v: impl Into<AtFrequency>) -> Self {
        self.at_frequency = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Timing`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Timing, BuildError> {
        Ok(Timing {
            on_date: self.on_date,
            within_date_range: self.within_date_range,
            at_frequency: self.at_frequency,
        })
    }
}
impl Timing {
    /// Return a new builder for this type.
    pub fn builder() -> TimingBuilder {
        TimingBuilder::new()
    }
}
///Used to indicate that a task is dependent on another task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Dependency {
    ///A machine-oriented identifier reference to a unique task.
    pub task_uuid: uuid::Uuid,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Dependency`].

Construct via [`Dependency::builder()`], chain setters, then call [`DependencyBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct DependencyBuilder {
    task_uuid: Option<uuid::Uuid>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl DependencyBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            task_uuid: None,
            remarks: None,
        }
    }
}
impl Default for DependencyBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl DependencyBuilder {
    ///Set the `task-uuid` field.
    pub fn task_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.task_uuid = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Dependency`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Dependency, BuildError> {
        let task_uuid = self
            .task_uuid
            .ok_or(BuildError::MissingField("task-uuid"))?;
        Ok(Dependency {
            task_uuid,
            remarks: self.remarks,
        })
    }
}
impl Dependency {
    /// Return a new builder for this type.
    pub fn builder() -> DependencyBuilder {
        DependencyBuilder::new()
    }
}
///Identifies an individual activity to be performed as part of a task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssociatedActivity {
    ///A machine-oriented identifier reference to an activity defined in the list of activities.
    pub activity_uuid: uuid::Uuid,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(default)]
    pub subjects: Vec<AssessmentSubject>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AssociatedActivity`].

Construct via [`AssociatedActivity::builder()`], chain setters, then call [`AssociatedActivityBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssociatedActivityBuilder {
    activity_uuid: Option<uuid::Uuid>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_roles: Vec<ResponsibleRole>,
    subjects: Vec<AssessmentSubject>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AssociatedActivityBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            activity_uuid: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_roles: Vec::new(),
            subjects: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for AssociatedActivityBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssociatedActivityBuilder {
    ///Set the `activity-uuid` field.
    pub fn activity_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.activity_uuid = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Append one entry to the `subjects` collection.
    pub fn subjects(mut self, v: impl Into<AssessmentSubject>) -> Self {
        self.subjects.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssociatedActivity`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssociatedActivity, BuildError> {
        let activity_uuid = self
            .activity_uuid
            .ok_or(BuildError::MissingField("activity-uuid"))?;
        Ok(AssociatedActivity {
            activity_uuid,
            props: self.props,
            links: self.links,
            responsible_roles: self.responsible_roles,
            subjects: self.subjects,
            remarks: self.remarks,
        })
    }
}
impl AssociatedActivity {
    /// Return a new builder for this type.
    pub fn builder() -> AssociatedActivityBuilder {
        AssociatedActivityBuilder::new()
    }
}
///Represents a scheduled event or milestone, which may be associated with a series of assessment actions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Task {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this task elsewhere in this or other OSCAL instances. The locally defined UUID of the task can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The type of task.
    #[serde(rename = "type")]
    pub type_: String,
    ///The title for this task.
    pub title: crate::primitives::MarkupLine,
    ///A human-readable description of this task.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///The timing under which the task is intended to occur.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timing: Option<Timing>,
    ///Used to indicate that a task is dependent on another task.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<Dependency>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<Task>,
    ///Identifies an individual activity to be performed as part of a task.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub associated_activities: Vec<AssociatedActivity>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subjects: Vec<AssessmentSubject>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Task`].

Construct via [`Task::builder()`], chain setters, then call [`TaskBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct TaskBuilder {
    uuid: Option<uuid::Uuid>,
    type_: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    timing: Option<Timing>,
    dependencies: Vec<Dependency>,
    tasks: Vec<Task>,
    associated_activities: Vec<AssociatedActivity>,
    subjects: Vec<AssessmentSubject>,
    responsible_roles: Vec<ResponsibleRole>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl TaskBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            type_: None,
            title: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            timing: None,
            dependencies: Vec::new(),
            tasks: Vec::new(),
            associated_activities: Vec::new(),
            subjects: Vec::new(),
            responsible_roles: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for TaskBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl TaskBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `timing` field.
    pub fn timing(mut self, v: impl Into<Timing>) -> Self {
        self.timing = Some(v.into());
        self
    }
    ///Append one entry to the `dependencies` collection.
    pub fn dependencies(mut self, v: impl Into<Dependency>) -> Self {
        self.dependencies.push(v.into());
        self
    }
    ///Append one entry to the `tasks` collection.
    pub fn tasks(mut self, v: impl Into<Task>) -> Self {
        self.tasks.push(v.into());
        self
    }
    ///Append one entry to the `associated-activities` collection.
    pub fn associated_activities(mut self, v: impl Into<AssociatedActivity>) -> Self {
        self.associated_activities.push(v.into());
        self
    }
    ///Append one entry to the `subjects` collection.
    pub fn subjects(mut self, v: impl Into<AssessmentSubject>) -> Self {
        self.subjects.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Task`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Task, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        Ok(Task {
            uuid,
            type_,
            title,
            description: self.description,
            props: self.props,
            links: self.links,
            timing: self.timing,
            dependencies: self.dependencies,
            tasks: self.tasks,
            associated_activities: self.associated_activities,
            subjects: self.subjects,
            responsible_roles: self.responsible_roles,
            remarks: self.remarks,
        })
    }
}
impl Task {
    /// Return a new builder for this type.
    pub fn builder() -> TaskBuilder {
        TaskBuilder::new()
    }
}
///Identifies the controls being assessed. In the assessment plan, these are the planned controls. In the assessment results, these are the actual controls, and reflects any changes from the plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ControlSelection {
    ///A human-readable description of in-scope controls specified for assessment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_all: Option<IncludeAll>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub include_controls: Vec<SelectControlById>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_controls: Vec<SelectControlById>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ControlSelection`].

Construct via [`ControlSelection::builder()`], chain setters, then call [`ControlSelectionBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ControlSelectionBuilder {
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    include_all: Option<IncludeAll>,
    include_controls: Vec<SelectControlById>,
    exclude_controls: Vec<SelectControlById>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ControlSelectionBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            include_all: None,
            include_controls: Vec::new(),
            exclude_controls: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ControlSelectionBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ControlSelectionBuilder {
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `include-all` field.
    pub fn include_all(mut self, v: impl Into<IncludeAll>) -> Self {
        self.include_all = Some(v.into());
        self
    }
    ///Append one entry to the `include-controls` collection.
    pub fn include_controls(mut self, v: impl Into<SelectControlById>) -> Self {
        self.include_controls.push(v.into());
        self
    }
    ///Append one entry to the `exclude-controls` collection.
    pub fn exclude_controls(mut self, v: impl Into<SelectControlById>) -> Self {
        self.exclude_controls.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ControlSelection`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ControlSelection, BuildError> {
        Ok(ControlSelection {
            description: self.description,
            props: self.props,
            links: self.links,
            include_all: self.include_all,
            include_controls: self.include_controls,
            exclude_controls: self.exclude_controls,
            remarks: self.remarks,
        })
    }
}
impl ControlSelection {
    /// Return a new builder for this type.
    pub fn builder() -> ControlSelectionBuilder {
        ControlSelectionBuilder::new()
    }
}
///Identifies the control objectives of the assessment. In the assessment plan, these are the planned objectives. In the assessment results, these are the assessed objectives, and reflects any changes from the plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ControlObjectiveSelection {
    ///A human-readable description of this collection of control objectives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_all: Option<IncludeAll>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub include_objectives: Vec<SelectObjectiveById>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_objectives: Vec<SelectObjectiveById>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ControlObjectiveSelection`].

Construct via [`ControlObjectiveSelection::builder()`], chain setters, then call [`ControlObjectiveSelectionBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ControlObjectiveSelectionBuilder {
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    include_all: Option<IncludeAll>,
    include_objectives: Vec<SelectObjectiveById>,
    exclude_objectives: Vec<SelectObjectiveById>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ControlObjectiveSelectionBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            include_all: None,
            include_objectives: Vec::new(),
            exclude_objectives: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ControlObjectiveSelectionBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ControlObjectiveSelectionBuilder {
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `include-all` field.
    pub fn include_all(mut self, v: impl Into<IncludeAll>) -> Self {
        self.include_all = Some(v.into());
        self
    }
    ///Append one entry to the `include-objectives` collection.
    pub fn include_objectives(mut self, v: impl Into<SelectObjectiveById>) -> Self {
        self.include_objectives.push(v.into());
        self
    }
    ///Append one entry to the `exclude-objectives` collection.
    pub fn exclude_objectives(mut self, v: impl Into<SelectObjectiveById>) -> Self {
        self.exclude_objectives.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ControlObjectiveSelection`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ControlObjectiveSelection, BuildError> {
        Ok(ControlObjectiveSelection {
            description: self.description,
            props: self.props,
            links: self.links,
            include_all: self.include_all,
            include_objectives: self.include_objectives,
            exclude_objectives: self.exclude_objectives,
            remarks: self.remarks,
        })
    }
}
impl ControlObjectiveSelection {
    /// Return a new builder for this type.
    pub fn builder() -> ControlObjectiveSelectionBuilder {
        ControlObjectiveSelectionBuilder::new()
    }
}
///Identifies the controls being assessed and their control objectives.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ReviewedControls {
    ///A human-readable description of control objectives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///Identifies the controls being assessed. In the assessment plan, these are the planned controls. In the assessment results, these are the actual controls, and reflects any changes from the plan.
    #[serde(default)]
    pub control_selections: Vec<ControlSelection>,
    ///Identifies the control objectives of the assessment. In the assessment plan, these are the planned objectives. In the assessment results, these are the assessed objectives, and reflects any changes from the plan.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub control_objective_selections: Vec<ControlObjectiveSelection>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ReviewedControls`].

Construct via [`ReviewedControls::builder()`], chain setters, then call [`ReviewedControlsBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ReviewedControlsBuilder {
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    control_selections: Vec<ControlSelection>,
    control_objective_selections: Vec<ControlObjectiveSelection>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ReviewedControlsBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            control_selections: Vec::new(),
            control_objective_selections: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ReviewedControlsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ReviewedControlsBuilder {
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `control-selections` collection.
    pub fn control_selections(mut self, v: impl Into<ControlSelection>) -> Self {
        self.control_selections.push(v.into());
        self
    }
    ///Append one entry to the `control-objective-selections` collection.
    pub fn control_objective_selections(mut self, v: impl Into<ControlObjectiveSelection>) -> Self {
        self.control_objective_selections.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ReviewedControls`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ReviewedControls, BuildError> {
        Ok(ReviewedControls {
            description: self.description,
            props: self.props,
            links: self.links,
            control_selections: self.control_selections,
            control_objective_selections: self.control_objective_selections,
            remarks: self.remarks,
        })
    }
}
impl ReviewedControls {
    /// Return a new builder for this type.
    pub fn builder() -> ReviewedControlsBuilder {
        ReviewedControlsBuilder::new()
    }
}
///Used to select a control for inclusion/exclusion based on one or more control identifiers. A set of statement identifiers can be used to target the inclusion/exclusion to only specific control statements providing more granularity over the specific statements that are within the assessment scope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SelectControlById {
    ///
    pub control_id: String,
    ///Used to constrain the selection to only specificity identified statements.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statement_ids: Vec<String>,
}
/**Builder for [`SelectControlById`].

Construct via [`SelectControlById::builder()`], chain setters, then call [`SelectControlByIdBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SelectControlByIdBuilder {
    control_id: Option<String>,
    statement_ids: Vec<String>,
}
impl SelectControlByIdBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            control_id: None,
            statement_ids: Vec::new(),
        }
    }
}
impl Default for SelectControlByIdBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SelectControlByIdBuilder {
    ///Set the `control-id` field.
    pub fn control_id(mut self, v: impl Into<String>) -> Self {
        self.control_id = Some(v.into());
        self
    }
    ///Append one entry to the `statement-ids` collection.
    pub fn statement_ids(mut self, v: impl Into<String>) -> Self {
        self.statement_ids.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SelectControlById`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SelectControlById, BuildError> {
        let control_id = self
            .control_id
            .ok_or(BuildError::MissingField("control-id"))?;
        Ok(SelectControlById {
            control_id,
            statement_ids: self.statement_ids,
        })
    }
}
impl SelectControlById {
    /// Return a new builder for this type.
    pub fn builder() -> SelectControlByIdBuilder {
        SelectControlByIdBuilder::new()
    }
}
///Used to select a control objective for inclusion/exclusion based on the control objective's identifier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SelectObjectiveById {
    ///
    pub objective_id: String,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SelectObjectiveById`].

Construct via [`SelectObjectiveById::builder()`], chain setters, then call [`SelectObjectiveByIdBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SelectObjectiveByIdBuilder {
    objective_id: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SelectObjectiveByIdBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            objective_id: None,
            remarks: None,
        }
    }
}
impl Default for SelectObjectiveByIdBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SelectObjectiveByIdBuilder {
    ///Set the `objective-id` field.
    pub fn objective_id(mut self, v: impl Into<String>) -> Self {
        self.objective_id = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SelectObjectiveById`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SelectObjectiveById, BuildError> {
        let objective_id = self
            .objective_id
            .ok_or(BuildError::MissingField("objective-id"))?;
        Ok(SelectObjectiveById {
            objective_id,
            remarks: self.remarks,
        })
    }
}
impl SelectObjectiveById {
    /// Return a new builder for this type.
    pub fn builder() -> SelectObjectiveByIdBuilder {
        SelectObjectiveByIdBuilder::new()
    }
}
///Assessment subjects will be identified while conducting the referenced activity-instance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Source {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference (in this or other OSCAL instances) an assessment activity to be performed as part of the event. The locally defined UUID of the task can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub task_uuid: uuid::Uuid,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Source`].

Construct via [`Source::builder()`], chain setters, then call [`SourceBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SourceBuilder {
    task_uuid: Option<uuid::Uuid>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SourceBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            task_uuid: None,
            remarks: None,
        }
    }
}
impl Default for SourceBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SourceBuilder {
    ///Set the `task-uuid` field.
    pub fn task_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.task_uuid = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Source`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Source, BuildError> {
        let task_uuid = self
            .task_uuid
            .ok_or(BuildError::MissingField("task-uuid"))?;
        Ok(Source {
            task_uuid,
            remarks: self.remarks,
        })
    }
}
impl Source {
    /// Return a new builder for this type.
    pub fn builder() -> SourceBuilder {
        SourceBuilder::new()
    }
}
///Used when the assessment subjects will be determined as part of one or more other assessment activities. These assessment subjects will be recorded in the assessment results in the assessment log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentSubjectPlaceholder {
    ///A machine-oriented, globally unique identifier for a set of assessment subjects that will be identified by a task or an activity that is part of a task. The locally defined UUID of the assessment subject placeholder can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///A human-readable description of intent of this assessment subject placeholder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///Assessment subjects will be identified while conducting the referenced activity-instance.
    #[serde(default)]
    pub sources: Vec<Source>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AssessmentSubjectPlaceholder`].

Construct via [`AssessmentSubjectPlaceholder::builder()`], chain setters, then call [`AssessmentSubjectPlaceholderBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentSubjectPlaceholderBuilder {
    uuid: Option<uuid::Uuid>,
    description: Option<crate::primitives::MarkupMultiline>,
    sources: Vec<Source>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AssessmentSubjectPlaceholderBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            description: None,
            sources: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for AssessmentSubjectPlaceholderBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentSubjectPlaceholderBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `sources` collection.
    pub fn sources(mut self, v: impl Into<Source>) -> Self {
        self.sources.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentSubjectPlaceholder`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentSubjectPlaceholder, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        Ok(AssessmentSubjectPlaceholder {
            uuid,
            description: self.description,
            sources: self.sources,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl AssessmentSubjectPlaceholder {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentSubjectPlaceholderBuilder {
        AssessmentSubjectPlaceholderBuilder::new()
    }
}
///Identifies system elements being assessed, such as components, inventory items, and locations. In the assessment plan, this identifies a planned assessment subject. In the assessment results this is an actual assessment subject, and reflects any changes from the plan. exactly what will be the focus of this assessment. Any subjects not identified in this way are out-of-scope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentSubject {
    ///Indicates the type of assessment subject, such as a component, inventory, item, location, or party represented by this selection statement.
    #[serde(rename = "type")]
    pub type_: String,
    ///A human-readable description of the collection of subjects being included in this assessment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_all: Option<IncludeAll>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub include_subjects: Vec<SelectSubjectById>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_subjects: Vec<SelectSubjectById>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AssessmentSubject`].

Construct via [`AssessmentSubject::builder()`], chain setters, then call [`AssessmentSubjectBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentSubjectBuilder {
    type_: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    include_all: Option<IncludeAll>,
    include_subjects: Vec<SelectSubjectById>,
    exclude_subjects: Vec<SelectSubjectById>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AssessmentSubjectBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            type_: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            include_all: None,
            include_subjects: Vec::new(),
            exclude_subjects: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for AssessmentSubjectBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentSubjectBuilder {
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `include-all` field.
    pub fn include_all(mut self, v: impl Into<IncludeAll>) -> Self {
        self.include_all = Some(v.into());
        self
    }
    ///Append one entry to the `include-subjects` collection.
    pub fn include_subjects(mut self, v: impl Into<SelectSubjectById>) -> Self {
        self.include_subjects.push(v.into());
        self
    }
    ///Append one entry to the `exclude-subjects` collection.
    pub fn exclude_subjects(mut self, v: impl Into<SelectSubjectById>) -> Self {
        self.exclude_subjects.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentSubject`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentSubject, BuildError> {
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        Ok(AssessmentSubject {
            type_,
            description: self.description,
            props: self.props,
            links: self.links,
            include_all: self.include_all,
            include_subjects: self.include_subjects,
            exclude_subjects: self.exclude_subjects,
            remarks: self.remarks,
        })
    }
}
impl AssessmentSubject {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentSubjectBuilder {
        AssessmentSubjectBuilder::new()
    }
}
///Identifies a set of assessment subjects to include/exclude by UUID.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SelectSubjectById {
    ///
    pub subject_uuid: String,
    ///
    #[serde(rename = "type")]
    pub type_: String,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SelectSubjectById`].

Construct via [`SelectSubjectById::builder()`], chain setters, then call [`SelectSubjectByIdBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SelectSubjectByIdBuilder {
    subject_uuid: Option<String>,
    type_: Option<String>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SelectSubjectByIdBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            subject_uuid: None,
            type_: None,
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for SelectSubjectByIdBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SelectSubjectByIdBuilder {
    ///Set the `subject-uuid` field.
    pub fn subject_uuid(mut self, v: impl Into<String>) -> Self {
        self.subject_uuid = Some(v.into());
        self
    }
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SelectSubjectById`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SelectSubjectById, BuildError> {
        let subject_uuid = self
            .subject_uuid
            .ok_or(BuildError::MissingField("subject-uuid"))?;
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        Ok(SelectSubjectById {
            subject_uuid,
            type_,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl SelectSubjectById {
    /// Return a new builder for this type.
    pub fn builder() -> SelectSubjectByIdBuilder {
        SelectSubjectByIdBuilder::new()
    }
}
///A human-oriented identifier reference to a resource. Use type to indicate whether the identified resource is a component, inventory item, location, user, or something else.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SubjectReference {
    ///
    pub subject_uuid: String,
    ///
    #[serde(rename = "type")]
    pub type_: String,
    ///The title or name for the referenced subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SubjectReference`].

Construct via [`SubjectReference::builder()`], chain setters, then call [`SubjectReferenceBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SubjectReferenceBuilder {
    subject_uuid: Option<String>,
    type_: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SubjectReferenceBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            subject_uuid: None,
            type_: None,
            title: None,
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for SubjectReferenceBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SubjectReferenceBuilder {
    ///Set the `subject-uuid` field.
    pub fn subject_uuid(mut self, v: impl Into<String>) -> Self {
        self.subject_uuid = Some(v.into());
        self
    }
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SubjectReference`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SubjectReference, BuildError> {
        let subject_uuid = self
            .subject_uuid
            .ok_or(BuildError::MissingField("subject-uuid"))?;
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        Ok(SubjectReference {
            subject_uuid,
            type_,
            title: self.title,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl SubjectReference {
    /// Return a new builder for this type.
    pub fn builder() -> SubjectReferenceBuilder {
        SubjectReferenceBuilder::new()
    }
}
///The set of components that are used by the assessment platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct UsesComponent {
    ///A machine-oriented identifier reference to a component that is implemented as part of an inventory item.
    pub component_uuid: uuid::Uuid,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_parties: Vec<ResponsibleParty>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`UsesComponent`].

Construct via [`UsesComponent::builder()`], chain setters, then call [`UsesComponentBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct UsesComponentBuilder {
    component_uuid: Option<uuid::Uuid>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_parties: Vec<ResponsibleParty>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl UsesComponentBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            component_uuid: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_parties: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for UsesComponentBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl UsesComponentBuilder {
    ///Set the `component-uuid` field.
    pub fn component_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.component_uuid = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-parties` collection.
    pub fn responsible_parties(mut self, v: impl Into<ResponsibleParty>) -> Self {
        self.responsible_parties.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`UsesComponent`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<UsesComponent, BuildError> {
        let component_uuid = self
            .component_uuid
            .ok_or(BuildError::MissingField("component-uuid"))?;
        Ok(UsesComponent {
            component_uuid,
            props: self.props,
            links: self.links,
            responsible_parties: self.responsible_parties,
            remarks: self.remarks,
        })
    }
}
impl UsesComponent {
    /// Return a new builder for this type.
    pub fn builder() -> UsesComponentBuilder {
        UsesComponentBuilder::new()
    }
}
///Used to represent the toolset used to perform aspects of the assessment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentPlatform {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this assessment platform elsewhere in this or other OSCAL instances. The locally defined UUID of the assessment platform can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The title or name for the assessment platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///The set of components that are used by the assessment platform.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uses_components: Vec<UsesComponent>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AssessmentPlatform`].

Construct via [`AssessmentPlatform::builder()`], chain setters, then call [`AssessmentPlatformBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentPlatformBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    props: Vec<Property>,
    links: Vec<Link>,
    uses_components: Vec<UsesComponent>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AssessmentPlatformBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            props: Vec::new(),
            links: Vec::new(),
            uses_components: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for AssessmentPlatformBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentPlatformBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `uses-components` collection.
    pub fn uses_components(mut self, v: impl Into<UsesComponent>) -> Self {
        self.uses_components.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentPlatform`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentPlatform, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        Ok(AssessmentPlatform {
            uuid,
            title: self.title,
            props: self.props,
            links: self.links,
            uses_components: self.uses_components,
            remarks: self.remarks,
        })
    }
}
impl AssessmentPlatform {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentPlatformBuilder {
        AssessmentPlatformBuilder::new()
    }
}
///Identifies the assets used to perform this assessment, such as the assessment team, scanning tools, and assumptions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentAssets {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<SystemComponent>,
    ///Used to represent the toolset used to perform aspects of the assessment.
    #[serde(default)]
    pub assessment_platforms: Vec<AssessmentPlatform>,
}
/**Builder for [`AssessmentAssets`].

Construct via [`AssessmentAssets::builder()`], chain setters, then call [`AssessmentAssetsBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentAssetsBuilder {
    components: Vec<SystemComponent>,
    assessment_platforms: Vec<AssessmentPlatform>,
}
impl AssessmentAssetsBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
            assessment_platforms: Vec::new(),
        }
    }
}
impl Default for AssessmentAssetsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentAssetsBuilder {
    ///Append one entry to the `components` collection.
    pub fn components(mut self, v: impl Into<SystemComponent>) -> Self {
        self.components.push(v.into());
        self
    }
    ///Append one entry to the `assessment-platforms` collection.
    pub fn assessment_platforms(mut self, v: impl Into<AssessmentPlatform>) -> Self {
        self.assessment_platforms.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentAssets`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentAssets, BuildError> {
        Ok(AssessmentAssets {
            components: self.components,
            assessment_platforms: self.assessment_platforms,
        })
    }
}
impl AssessmentAssets {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentAssetsBuilder {
        AssessmentAssetsBuilder::new()
    }
}
///A determination of if the objective is satisfied or not within a given system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct FindingTargetStatus {
    ///An indication as to whether the objective is satisfied or not.
    pub state: String,
    ///The reason the objective was given it's status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`FindingTargetStatus`].

Construct via [`FindingTargetStatus::builder()`], chain setters, then call [`FindingTargetStatusBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct FindingTargetStatusBuilder {
    state: Option<String>,
    reason: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl FindingTargetStatusBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            state: None,
            reason: None,
            remarks: None,
        }
    }
}
impl Default for FindingTargetStatusBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl FindingTargetStatusBuilder {
    ///Set the `state` field.
    pub fn state(mut self, v: impl Into<String>) -> Self {
        self.state = Some(v.into());
        self
    }
    ///Set the `reason` field.
    pub fn reason(mut self, v: impl Into<String>) -> Self {
        self.reason = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`FindingTargetStatus`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<FindingTargetStatus, BuildError> {
        let state = self.state.ok_or(BuildError::MissingField("state"))?;
        Ok(FindingTargetStatus {
            state,
            reason: self.reason,
            remarks: self.remarks,
        })
    }
}
impl FindingTargetStatus {
    /// Return a new builder for this type.
    pub fn builder() -> FindingTargetStatusBuilder {
        FindingTargetStatusBuilder::new()
    }
}
///Captures an assessor's conclusions regarding the degree to which an objective is satisfied.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct FindingTarget {
    ///Identifies the type of the target.
    #[serde(rename = "type")]
    pub type_: String,
    ///A machine-oriented identifier reference for a specific target qualified by the type.
    pub target_id: String,
    ///The title for this objective status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///A human-readable description of the assessor's conclusions regarding the degree to which an objective is satisfied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///A determination of if the objective is satisfied or not within a given system.
    pub status: FindingTargetStatus,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implementation_status: Option<ImplementationStatus>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`FindingTarget`].

Construct via [`FindingTarget::builder()`], chain setters, then call [`FindingTargetBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct FindingTargetBuilder {
    type_: Option<String>,
    target_id: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    status: Option<FindingTargetStatus>,
    implementation_status: Option<ImplementationStatus>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl FindingTargetBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            type_: None,
            target_id: None,
            title: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            status: None,
            implementation_status: None,
            remarks: None,
        }
    }
}
impl Default for FindingTargetBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl FindingTargetBuilder {
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `target-id` field.
    pub fn target_id(mut self, v: impl Into<String>) -> Self {
        self.target_id = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `status` field.
    pub fn status(mut self, v: impl Into<FindingTargetStatus>) -> Self {
        self.status = Some(v.into());
        self
    }
    ///Set the `implementation-status` field.
    pub fn implementation_status(mut self, v: impl Into<ImplementationStatus>) -> Self {
        self.implementation_status = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`FindingTarget`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<FindingTarget, BuildError> {
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        let target_id = self
            .target_id
            .ok_or(BuildError::MissingField("target-id"))?;
        let status = self.status.ok_or(BuildError::MissingField("status"))?;
        Ok(FindingTarget {
            type_,
            target_id,
            title: self.title,
            description: self.description,
            props: self.props,
            links: self.links,
            status,
            implementation_status: self.implementation_status,
            remarks: self.remarks,
        })
    }
}
impl FindingTarget {
    /// Return a new builder for this type.
    pub fn builder() -> FindingTargetBuilder {
        FindingTargetBuilder::new()
    }
}
///Describes an individual finding.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Finding {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this finding in this or other OSCAL instances. The locally defined UUID of the finding can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The title for this finding.
    pub title: crate::primitives::MarkupLine,
    ///A human-readable description of this finding.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub origins: Vec<Origin>,
    ///
    pub target: FindingTarget,
    ///A machine-oriented identifier reference to the implementation statement in the SSP to which this finding is related.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implementation_statement_uuid: Option<uuid::Uuid>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_observations: Vec<RelatedObservation>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_risks: Vec<AssociatedRisk>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Finding`].

Construct via [`Finding::builder()`], chain setters, then call [`FindingBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct FindingBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    origins: Vec<Origin>,
    target: Option<FindingTarget>,
    implementation_statement_uuid: Option<uuid::Uuid>,
    related_observations: Vec<RelatedObservation>,
    related_risks: Vec<AssociatedRisk>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl FindingBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            origins: Vec::new(),
            target: None,
            implementation_statement_uuid: None,
            related_observations: Vec::new(),
            related_risks: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for FindingBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl FindingBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `origins` collection.
    pub fn origins(mut self, v: impl Into<Origin>) -> Self {
        self.origins.push(v.into());
        self
    }
    ///Set the `target` field.
    pub fn target(mut self, v: impl Into<FindingTarget>) -> Self {
        self.target = Some(v.into());
        self
    }
    ///Set the `implementation-statement-uuid` field.
    pub fn implementation_statement_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.implementation_statement_uuid = Some(v.into());
        self
    }
    ///Append one entry to the `related-observations` collection.
    pub fn related_observations(mut self, v: impl Into<RelatedObservation>) -> Self {
        self.related_observations.push(v.into());
        self
    }
    ///Append one entry to the `related-risks` collection.
    pub fn related_risks(mut self, v: impl Into<AssociatedRisk>) -> Self {
        self.related_risks.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Finding`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Finding, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        let target = self.target.ok_or(BuildError::MissingField("target"))?;
        Ok(Finding {
            uuid,
            title,
            description,
            props: self.props,
            links: self.links,
            origins: self.origins,
            target,
            implementation_statement_uuid: self.implementation_statement_uuid,
            related_observations: self.related_observations,
            related_risks: self.related_risks,
            remarks: self.remarks,
        })
    }
}
impl Finding {
    /// Return a new builder for this type.
    pub fn builder() -> FindingBuilder {
        FindingBuilder::new()
    }
}
///Relates the identified element to a set of referenced observations that were used to support its determination.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RelatedObservation {
    ///A machine-oriented identifier reference to an observation defined in the list of observations.
    pub observation_uuid: uuid::Uuid,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`RelatedObservation`].

Construct via [`RelatedObservation::builder()`], chain setters, then call [`RelatedObservationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RelatedObservationBuilder {
    observation_uuid: Option<uuid::Uuid>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl RelatedObservationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            observation_uuid: None,
            remarks: None,
        }
    }
}
impl Default for RelatedObservationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RelatedObservationBuilder {
    ///Set the `observation-uuid` field.
    pub fn observation_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.observation_uuid = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`RelatedObservation`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<RelatedObservation, BuildError> {
        let observation_uuid = self
            .observation_uuid
            .ok_or(BuildError::MissingField("observation-uuid"))?;
        Ok(RelatedObservation {
            observation_uuid,
            remarks: self.remarks,
        })
    }
}
impl RelatedObservation {
    /// Return a new builder for this type.
    pub fn builder() -> RelatedObservationBuilder {
        RelatedObservationBuilder::new()
    }
}
///Relates the finding to a set of referenced risks that were used to determine the finding.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssociatedRisk {
    ///A machine-oriented identifier reference to a risk defined in the list of risks.
    pub risk_uuid: uuid::Uuid,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AssociatedRisk`].

Construct via [`AssociatedRisk::builder()`], chain setters, then call [`AssociatedRiskBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssociatedRiskBuilder {
    risk_uuid: Option<uuid::Uuid>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AssociatedRiskBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            risk_uuid: None,
            remarks: None,
        }
    }
}
impl Default for AssociatedRiskBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssociatedRiskBuilder {
    ///Set the `risk-uuid` field.
    pub fn risk_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.risk_uuid = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssociatedRisk`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssociatedRisk, BuildError> {
        let risk_uuid = self
            .risk_uuid
            .ok_or(BuildError::MissingField("risk-uuid"))?;
        Ok(AssociatedRisk {
            risk_uuid,
            remarks: self.remarks,
        })
    }
}
impl AssociatedRisk {
    /// Return a new builder for this type.
    pub fn builder() -> AssociatedRiskBuilder {
        AssociatedRiskBuilder::new()
    }
}
///Links this observation to relevant evidence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RelevantEvidence {
    ///A resolvable URL reference to relevant evidence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<crate::primitives::UriReference>,
    ///A human-readable description of this evidence.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`RelevantEvidence`].

Construct via [`RelevantEvidence::builder()`], chain setters, then call [`RelevantEvidenceBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RelevantEvidenceBuilder {
    href: Option<crate::primitives::UriReference>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl RelevantEvidenceBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            href: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for RelevantEvidenceBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RelevantEvidenceBuilder {
    ///Set the `href` field.
    pub fn href(mut self, v: impl Into<crate::primitives::UriReference>) -> Self {
        self.href = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`RelevantEvidence`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<RelevantEvidence, BuildError> {
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(RelevantEvidence {
            href: self.href,
            description,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl RelevantEvidence {
    /// Return a new builder for this type.
    pub fn builder() -> RelevantEvidenceBuilder {
        RelevantEvidenceBuilder::new()
    }
}
///Describes an individual observation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Observation {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this observation elsewhere in this or other OSCAL instances. The locally defined UUID of the observation can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The title for this observation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///A human-readable description of this assessment observation.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///Identifies how the observation was made.
    #[serde(default)]
    pub methods: Vec<String>,
    ///Identifies the nature of the observation. More than one may be used to further qualify and enable filtering.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub origins: Vec<Origin>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subjects: Vec<SubjectReference>,
    ///Links this observation to relevant evidence.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relevant_evidence: Vec<RelevantEvidence>,
    ///Date/time stamp identifying when the finding information was collected.
    pub collected: chrono::DateTime<chrono::Utc>,
    ///Date/time identifying when the finding information is out-of-date and no longer valid. Typically used with continuous assessment scenarios.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires: Option<chrono::DateTime<chrono::Utc>>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Observation`].

Construct via [`Observation::builder()`], chain setters, then call [`ObservationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ObservationBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    methods: Vec<String>,
    types: Vec<String>,
    origins: Vec<Origin>,
    subjects: Vec<SubjectReference>,
    relevant_evidence: Vec<RelevantEvidence>,
    collected: Option<chrono::DateTime<chrono::Utc>>,
    expires: Option<chrono::DateTime<chrono::Utc>>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ObservationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            methods: Vec::new(),
            types: Vec::new(),
            origins: Vec::new(),
            subjects: Vec::new(),
            relevant_evidence: Vec::new(),
            collected: None,
            expires: None,
            remarks: None,
        }
    }
}
impl Default for ObservationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ObservationBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `methods` collection.
    pub fn methods(mut self, v: impl Into<String>) -> Self {
        self.methods.push(v.into());
        self
    }
    ///Append one entry to the `types` collection.
    pub fn types(mut self, v: impl Into<String>) -> Self {
        self.types.push(v.into());
        self
    }
    ///Append one entry to the `origins` collection.
    pub fn origins(mut self, v: impl Into<Origin>) -> Self {
        self.origins.push(v.into());
        self
    }
    ///Append one entry to the `subjects` collection.
    pub fn subjects(mut self, v: impl Into<SubjectReference>) -> Self {
        self.subjects.push(v.into());
        self
    }
    ///Append one entry to the `relevant-evidence` collection.
    pub fn relevant_evidence(mut self, v: impl Into<RelevantEvidence>) -> Self {
        self.relevant_evidence.push(v.into());
        self
    }
    ///Set the `collected` field.
    pub fn collected(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.collected = Some(v.into());
        self
    }
    ///Set the `expires` field.
    pub fn expires(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.expires = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Observation`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Observation, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        let collected = self
            .collected
            .ok_or(BuildError::MissingField("collected"))?;
        Ok(Observation {
            uuid,
            title: self.title,
            description,
            props: self.props,
            links: self.links,
            methods: self.methods,
            types: self.types,
            origins: self.origins,
            subjects: self.subjects,
            relevant_evidence: self.relevant_evidence,
            collected,
            expires: self.expires,
            remarks: self.remarks,
        })
    }
}
impl Observation {
    /// Return a new builder for this type.
    pub fn builder() -> ObservationBuilder {
        ObservationBuilder::new()
    }
}
///Identifies the source of the finding, such as a tool, interviewed person, or activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Origin {
    ///
    #[serde(default)]
    pub actors: Vec<OriginActor>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_tasks: Vec<RelatedTask>,
}
/**Builder for [`Origin`].

Construct via [`Origin::builder()`], chain setters, then call [`OriginBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct OriginBuilder {
    actors: Vec<OriginActor>,
    related_tasks: Vec<RelatedTask>,
}
impl OriginBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            actors: Vec::new(),
            related_tasks: Vec::new(),
        }
    }
}
impl Default for OriginBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl OriginBuilder {
    ///Append one entry to the `actors` collection.
    pub fn actors(mut self, v: impl Into<OriginActor>) -> Self {
        self.actors.push(v.into());
        self
    }
    ///Append one entry to the `related-tasks` collection.
    pub fn related_tasks(mut self, v: impl Into<RelatedTask>) -> Self {
        self.related_tasks.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Origin`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Origin, BuildError> {
        Ok(Origin {
            actors: self.actors,
            related_tasks: self.related_tasks,
        })
    }
}
impl Origin {
    /// Return a new builder for this type.
    pub fn builder() -> OriginBuilder {
        OriginBuilder::new()
    }
}
///The actor that produces an observation, a finding, or a risk. One or more actor type can be used to specify a person that is using a tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct OriginActor {
    ///The kind of actor.
    #[serde(rename = "type")]
    pub type_: String,
    ///A machine-oriented identifier reference to the tool or person based on the associated type.
    pub actor_uuid: uuid::Uuid,
    ///For a party, this can optionally be used to specify the role the actor was performing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_id: Option<String>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
}
/**Builder for [`OriginActor`].

Construct via [`OriginActor::builder()`], chain setters, then call [`OriginActorBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct OriginActorBuilder {
    type_: Option<String>,
    actor_uuid: Option<uuid::Uuid>,
    role_id: Option<String>,
    props: Vec<Property>,
    links: Vec<Link>,
}
impl OriginActorBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            type_: None,
            actor_uuid: None,
            role_id: None,
            props: Vec::new(),
            links: Vec::new(),
        }
    }
}
impl Default for OriginActorBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl OriginActorBuilder {
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `actor-uuid` field.
    pub fn actor_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.actor_uuid = Some(v.into());
        self
    }
    ///Set the `role-id` field.
    pub fn role_id(mut self, v: impl Into<String>) -> Self {
        self.role_id = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`OriginActor`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<OriginActor, BuildError> {
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        let actor_uuid = self
            .actor_uuid
            .ok_or(BuildError::MissingField("actor-uuid"))?;
        Ok(OriginActor {
            type_,
            actor_uuid,
            role_id: self.role_id,
            props: self.props,
            links: self.links,
        })
    }
}
impl OriginActor {
    /// Return a new builder for this type.
    pub fn builder() -> OriginActorBuilder {
        OriginActorBuilder::new()
    }
}
///Used to detail assessment subjects that were identified by this task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct IdentifiedSubject {
    ///A machine-oriented identifier reference to a unique assessment subject placeholder defined by this task.
    pub subject_placeholder_uuid: uuid::Uuid,
    ///
    #[serde(default)]
    pub subjects: Vec<AssessmentSubject>,
}
/**Builder for [`IdentifiedSubject`].

Construct via [`IdentifiedSubject::builder()`], chain setters, then call [`IdentifiedSubjectBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct IdentifiedSubjectBuilder {
    subject_placeholder_uuid: Option<uuid::Uuid>,
    subjects: Vec<AssessmentSubject>,
}
impl IdentifiedSubjectBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            subject_placeholder_uuid: None,
            subjects: Vec::new(),
        }
    }
}
impl Default for IdentifiedSubjectBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl IdentifiedSubjectBuilder {
    ///Set the `subject-placeholder-uuid` field.
    pub fn subject_placeholder_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.subject_placeholder_uuid = Some(v.into());
        self
    }
    ///Append one entry to the `subjects` collection.
    pub fn subjects(mut self, v: impl Into<AssessmentSubject>) -> Self {
        self.subjects.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`IdentifiedSubject`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<IdentifiedSubject, BuildError> {
        let subject_placeholder_uuid = self
            .subject_placeholder_uuid
            .ok_or(BuildError::MissingField("subject-placeholder-uuid"))?;
        Ok(IdentifiedSubject {
            subject_placeholder_uuid,
            subjects: self.subjects,
        })
    }
}
impl IdentifiedSubject {
    /// Return a new builder for this type.
    pub fn builder() -> IdentifiedSubjectBuilder {
        IdentifiedSubjectBuilder::new()
    }
}
///Identifies an individual task for which the containing object is a consequence of.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RelatedTask {
    ///A machine-oriented identifier reference to a unique task.
    pub task_uuid: uuid::Uuid,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_parties: Vec<ResponsibleParty>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subjects: Vec<AssessmentSubject>,
    ///Used to detail assessment subjects that were identified by this task.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identified_subject: Option<IdentifiedSubject>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`RelatedTask`].

Construct via [`RelatedTask::builder()`], chain setters, then call [`RelatedTaskBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RelatedTaskBuilder {
    task_uuid: Option<uuid::Uuid>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_parties: Vec<ResponsibleParty>,
    subjects: Vec<AssessmentSubject>,
    identified_subject: Option<IdentifiedSubject>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl RelatedTaskBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            task_uuid: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_parties: Vec::new(),
            subjects: Vec::new(),
            identified_subject: None,
            remarks: None,
        }
    }
}
impl Default for RelatedTaskBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RelatedTaskBuilder {
    ///Set the `task-uuid` field.
    pub fn task_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.task_uuid = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-parties` collection.
    pub fn responsible_parties(mut self, v: impl Into<ResponsibleParty>) -> Self {
        self.responsible_parties.push(v.into());
        self
    }
    ///Append one entry to the `subjects` collection.
    pub fn subjects(mut self, v: impl Into<AssessmentSubject>) -> Self {
        self.subjects.push(v.into());
        self
    }
    ///Set the `identified-subject` field.
    pub fn identified_subject(mut self, v: impl Into<IdentifiedSubject>) -> Self {
        self.identified_subject = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`RelatedTask`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<RelatedTask, BuildError> {
        let task_uuid = self
            .task_uuid
            .ok_or(BuildError::MissingField("task-uuid"))?;
        Ok(RelatedTask {
            task_uuid,
            props: self.props,
            links: self.links,
            responsible_parties: self.responsible_parties,
            subjects: self.subjects,
            identified_subject: self.identified_subject,
            remarks: self.remarks,
        })
    }
}
impl RelatedTask {
    /// Return a new builder for this type.
    pub fn builder() -> RelatedTaskBuilder {
        RelatedTaskBuilder::new()
    }
}
///A pointer, by ID, to an externally-defined threat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ThreatId {
    ///Specifies the source of the threat information.
    pub system: url::Url,
    ///An optional location for the threat data, from which this ID originates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<crate::primitives::UriReference>,
    #[serde(rename = "id", skip_serializing_if = "Option::is_none")]
    pub value: Option<url::Url>,
}
///Describes an existing mitigating factor that may affect the overall determination of the risk, with an optional link to an implementation statement in the SSP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct MitigatingFactor {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this mitigating factor elsewhere in this or other OSCAL instances. The locally defined UUID of the mitigating factor can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this implementation statement elsewhere in this or other OSCAL instancess. The locally defined UUID of the implementation statement can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implementation_uuid: Option<uuid::Uuid>,
    ///A human-readable description of this mitigating factor.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subjects: Vec<SubjectReference>,
}
/**Builder for [`MitigatingFactor`].

Construct via [`MitigatingFactor::builder()`], chain setters, then call [`MitigatingFactorBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct MitigatingFactorBuilder {
    uuid: Option<uuid::Uuid>,
    implementation_uuid: Option<uuid::Uuid>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    subjects: Vec<SubjectReference>,
}
impl MitigatingFactorBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            implementation_uuid: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            subjects: Vec::new(),
        }
    }
}
impl Default for MitigatingFactorBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl MitigatingFactorBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `implementation-uuid` field.
    pub fn implementation_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.implementation_uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `subjects` collection.
    pub fn subjects(mut self, v: impl Into<SubjectReference>) -> Self {
        self.subjects.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`MitigatingFactor`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<MitigatingFactor, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(MitigatingFactor {
            uuid,
            implementation_uuid: self.implementation_uuid,
            description,
            props: self.props,
            links: self.links,
            subjects: self.subjects,
        })
    }
}
impl MitigatingFactor {
    /// Return a new builder for this type.
    pub fn builder() -> MitigatingFactorBuilder {
        MitigatingFactorBuilder::new()
    }
}
///Identifies an individual risk response that this log entry is for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RelatedResponse {
    ///A machine-oriented identifier reference to a unique risk response.
    pub response_uuid: uuid::Uuid,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_tasks: Vec<RelatedTask>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`RelatedResponse`].

Construct via [`RelatedResponse::builder()`], chain setters, then call [`RelatedResponseBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RelatedResponseBuilder {
    response_uuid: Option<uuid::Uuid>,
    props: Vec<Property>,
    links: Vec<Link>,
    related_tasks: Vec<RelatedTask>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl RelatedResponseBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            response_uuid: None,
            props: Vec::new(),
            links: Vec::new(),
            related_tasks: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for RelatedResponseBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RelatedResponseBuilder {
    ///Set the `response-uuid` field.
    pub fn response_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.response_uuid = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `related-tasks` collection.
    pub fn related_tasks(mut self, v: impl Into<RelatedTask>) -> Self {
        self.related_tasks.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`RelatedResponse`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<RelatedResponse, BuildError> {
        let response_uuid = self
            .response_uuid
            .ok_or(BuildError::MissingField("response-uuid"))?;
        Ok(RelatedResponse {
            response_uuid,
            props: self.props,
            links: self.links,
            related_tasks: self.related_tasks,
            remarks: self.remarks,
        })
    }
}
impl RelatedResponse {
    /// Return a new builder for this type.
    pub fn builder() -> RelatedResponseBuilder {
        RelatedResponseBuilder::new()
    }
}
///Identifies an individual risk response that occurred as part of managing an identified risk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Entry {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this risk log entry elsewhere in this or other OSCAL instances. The locally defined UUID of the risk log entry can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The title for this risk log entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///A human-readable description of what was done regarding the risk.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///Identifies the start date and time of the event.
    pub start: chrono::DateTime<chrono::Utc>,
    ///Identifies the end date and time of the event. If the event is a point in time, the start and end will be the same date and time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<chrono::DateTime<chrono::Utc>>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub logged_by: Vec<LoggedBy>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_change: Option<String>,
    ///Identifies an individual risk response that this log entry is for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_responses: Vec<RelatedResponse>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Entry`].

Construct via [`Entry::builder()`], chain setters, then call [`EntryBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct EntryBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    start: Option<chrono::DateTime<chrono::Utc>>,
    end: Option<chrono::DateTime<chrono::Utc>>,
    props: Vec<Property>,
    links: Vec<Link>,
    logged_by: Vec<LoggedBy>,
    status_change: Option<String>,
    related_responses: Vec<RelatedResponse>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl EntryBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            start: None,
            end: None,
            props: Vec::new(),
            links: Vec::new(),
            logged_by: Vec::new(),
            status_change: None,
            related_responses: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for EntryBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl EntryBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Set the `start` field.
    pub fn start(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.start = Some(v.into());
        self
    }
    ///Set the `end` field.
    pub fn end(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.end = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `logged-by` collection.
    pub fn logged_by(mut self, v: impl Into<LoggedBy>) -> Self {
        self.logged_by.push(v.into());
        self
    }
    ///Set the `status-change` field.
    pub fn status_change(mut self, v: impl Into<String>) -> Self {
        self.status_change = Some(v.into());
        self
    }
    ///Append one entry to the `related-responses` collection.
    pub fn related_responses(mut self, v: impl Into<RelatedResponse>) -> Self {
        self.related_responses.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Entry`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Entry, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let start = self.start.ok_or(BuildError::MissingField("start"))?;
        Ok(Entry {
            uuid,
            title: self.title,
            description: self.description,
            start,
            end: self.end,
            props: self.props,
            links: self.links,
            logged_by: self.logged_by,
            status_change: self.status_change,
            related_responses: self.related_responses,
            remarks: self.remarks,
        })
    }
}
impl Entry {
    /// Return a new builder for this type.
    pub fn builder() -> EntryBuilder {
        EntryBuilder::new()
    }
}
///A log of all risk-related tasks taken.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RiskLog {
    ///Identifies an individual risk response that occurred as part of managing an identified risk.
    #[serde(default)]
    pub entries: Vec<Entry>,
}
/**Builder for [`RiskLog`].

Construct via [`RiskLog::builder()`], chain setters, then call [`RiskLogBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RiskLogBuilder {
    entries: Vec<Entry>,
}
impl RiskLogBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}
impl Default for RiskLogBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RiskLogBuilder {
    ///Append one entry to the `entries` collection.
    pub fn entries(mut self, v: impl Into<Entry>) -> Self {
        self.entries.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`RiskLog`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<RiskLog, BuildError> {
        Ok(RiskLog {
            entries: self.entries,
        })
    }
}
impl RiskLog {
    /// Return a new builder for this type.
    pub fn builder() -> RiskLogBuilder {
        RiskLogBuilder::new()
    }
}
///An identified risk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Risk {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this risk elsewhere in this or other OSCAL instances. The locally defined UUID of the risk can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The title for this risk.
    pub title: crate::primitives::MarkupLine,
    ///A human-readable summary of the identified risk, to include a statement of how the risk impacts the system.
    pub description: crate::primitives::MarkupMultiline,
    ///An summary of impact for how the risk affects the system.
    pub statement: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    pub status: String,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub origins: Vec<Origin>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub threat_ids: Vec<ThreatId>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub characterizations: Vec<Characterization>,
    ///Describes an existing mitigating factor that may affect the overall determination of the risk, with an optional link to an implementation statement in the SSP.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mitigating_factors: Vec<MitigatingFactor>,
    ///The date/time by which the risk must be resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<chrono::DateTime<chrono::Utc>>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remediations: Vec<Response>,
    ///A log of all risk-related tasks taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_log: Option<RiskLog>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_observations: Vec<RelatedObservation>,
}
/**Builder for [`Risk`].

Construct via [`Risk::builder()`], chain setters, then call [`RiskBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RiskBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    statement: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    status: Option<String>,
    origins: Vec<Origin>,
    threat_ids: Vec<ThreatId>,
    characterizations: Vec<Characterization>,
    mitigating_factors: Vec<MitigatingFactor>,
    deadline: Option<chrono::DateTime<chrono::Utc>>,
    remediations: Vec<Response>,
    risk_log: Option<RiskLog>,
    related_observations: Vec<RelatedObservation>,
}
impl RiskBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            statement: None,
            props: Vec::new(),
            links: Vec::new(),
            status: None,
            origins: Vec::new(),
            threat_ids: Vec::new(),
            characterizations: Vec::new(),
            mitigating_factors: Vec::new(),
            deadline: None,
            remediations: Vec::new(),
            risk_log: None,
            related_observations: Vec::new(),
        }
    }
}
impl Default for RiskBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RiskBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Set the `statement` field.
    pub fn statement(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.statement = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `status` field.
    pub fn status(mut self, v: impl Into<String>) -> Self {
        self.status = Some(v.into());
        self
    }
    ///Append one entry to the `origins` collection.
    pub fn origins(mut self, v: impl Into<Origin>) -> Self {
        self.origins.push(v.into());
        self
    }
    ///Append one entry to the `threat-ids` collection.
    pub fn threat_ids(mut self, v: impl Into<ThreatId>) -> Self {
        self.threat_ids.push(v.into());
        self
    }
    ///Append one entry to the `characterizations` collection.
    pub fn characterizations(mut self, v: impl Into<Characterization>) -> Self {
        self.characterizations.push(v.into());
        self
    }
    ///Append one entry to the `mitigating-factors` collection.
    pub fn mitigating_factors(mut self, v: impl Into<MitigatingFactor>) -> Self {
        self.mitigating_factors.push(v.into());
        self
    }
    ///Set the `deadline` field.
    pub fn deadline(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.deadline = Some(v.into());
        self
    }
    ///Append one entry to the `remediations` collection.
    pub fn remediations(mut self, v: impl Into<Response>) -> Self {
        self.remediations.push(v.into());
        self
    }
    ///Set the `risk-log` field.
    pub fn risk_log(mut self, v: impl Into<RiskLog>) -> Self {
        self.risk_log = Some(v.into());
        self
    }
    ///Append one entry to the `related-observations` collection.
    pub fn related_observations(mut self, v: impl Into<RelatedObservation>) -> Self {
        self.related_observations.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Risk`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Risk, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        let statement = self
            .statement
            .ok_or(BuildError::MissingField("statement"))?;
        let status = self.status.ok_or(BuildError::MissingField("status"))?;
        Ok(Risk {
            uuid,
            title,
            description,
            statement,
            props: self.props,
            links: self.links,
            status,
            origins: self.origins,
            threat_ids: self.threat_ids,
            characterizations: self.characterizations,
            mitigating_factors: self.mitigating_factors,
            deadline: self.deadline,
            remediations: self.remediations,
            risk_log: self.risk_log,
            related_observations: self.related_observations,
        })
    }
}
impl Risk {
    /// Return a new builder for this type.
    pub fn builder() -> RiskBuilder {
        RiskBuilder::new()
    }
}
///Used to indicate who created a log entry in what role.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct LoggedBy {
    ///A machine-oriented identifier reference to the party who is making the log entry.
    pub party_uuid: uuid::Uuid,
    ///A point to the role-id of the role in which the party is making the log entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_id: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`LoggedBy`].

Construct via [`LoggedBy::builder()`], chain setters, then call [`LoggedByBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct LoggedByBuilder {
    party_uuid: Option<uuid::Uuid>,
    role_id: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl LoggedByBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            party_uuid: None,
            role_id: None,
            remarks: None,
        }
    }
}
impl Default for LoggedByBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl LoggedByBuilder {
    ///Set the `party-uuid` field.
    pub fn party_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.party_uuid = Some(v.into());
        self
    }
    ///Set the `role-id` field.
    pub fn role_id(mut self, v: impl Into<String>) -> Self {
        self.role_id = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`LoggedBy`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<LoggedBy, BuildError> {
        let party_uuid = self
            .party_uuid
            .ok_or(BuildError::MissingField("party-uuid"))?;
        Ok(LoggedBy {
            party_uuid,
            role_id: self.role_id,
            remarks: self.remarks,
        })
    }
}
impl LoggedBy {
    /// Return a new builder for this type.
    pub fn builder() -> LoggedByBuilder {
        LoggedByBuilder::new()
    }
}
///An individual characteristic that is part of a larger set produced by the same actor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Facet {
    ///The name of the risk metric within the specified system.
    pub name: String,
    ///Specifies the naming system under which this risk metric is organized, which allows for the same names to be used in different systems controlled by different parties. This avoids the potential of a name clash.
    pub system: url::Url,
    ///Indicates the value of the facet.
    pub value: String,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Facet`].

Construct via [`Facet::builder()`], chain setters, then call [`FacetBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct FacetBuilder {
    name: Option<String>,
    system: Option<url::Url>,
    value: Option<String>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl FacetBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            name: None,
            system: None,
            value: None,
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for FacetBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl FacetBuilder {
    ///Set the `name` field.
    pub fn name(mut self, v: impl Into<String>) -> Self {
        self.name = Some(v.into());
        self
    }
    ///Set the `system` field.
    pub fn system(mut self, v: impl Into<url::Url>) -> Self {
        self.system = Some(v.into());
        self
    }
    ///Set the `value` field.
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Facet`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Facet, BuildError> {
        let name = self.name.ok_or(BuildError::MissingField("name"))?;
        let system = self.system.ok_or(BuildError::MissingField("system"))?;
        let value = self.value.ok_or(BuildError::MissingField("value"))?;
        Ok(Facet {
            name,
            system,
            value,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl Facet {
    /// Return a new builder for this type.
    pub fn builder() -> FacetBuilder {
        FacetBuilder::new()
    }
}
///A collection of descriptive data about the containing object from a specific origin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Characterization {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    pub origin: Origin,
    ///An individual characteristic that is part of a larger set produced by the same actor.
    #[serde(default)]
    pub facets: Vec<Facet>,
}
/**Builder for [`Characterization`].

Construct via [`Characterization::builder()`], chain setters, then call [`CharacterizationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct CharacterizationBuilder {
    props: Vec<Property>,
    links: Vec<Link>,
    origin: Option<Origin>,
    facets: Vec<Facet>,
}
impl CharacterizationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            props: Vec::new(),
            links: Vec::new(),
            origin: None,
            facets: Vec::new(),
        }
    }
}
impl Default for CharacterizationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl CharacterizationBuilder {
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `origin` field.
    pub fn origin(mut self, v: impl Into<Origin>) -> Self {
        self.origin = Some(v.into());
        self
    }
    ///Append one entry to the `facets` collection.
    pub fn facets(mut self, v: impl Into<Facet>) -> Self {
        self.facets.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Characterization`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Characterization, BuildError> {
        let origin = self.origin.ok_or(BuildError::MissingField("origin"))?;
        Ok(Characterization {
            props: self.props,
            links: self.links,
            origin,
            facets: self.facets,
        })
    }
}
impl Characterization {
    /// Return a new builder for this type.
    pub fn builder() -> CharacterizationBuilder {
        CharacterizationBuilder::new()
    }
}
///Identifies an asset required to achieve remediation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RequiredAsset {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this required asset elsewhere in this or other OSCAL instances. The locally defined UUID of the asset can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subjects: Vec<SubjectReference>,
    ///The title for this required asset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///A human-readable description of this required asset.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`RequiredAsset`].

Construct via [`RequiredAsset::builder()`], chain setters, then call [`RequiredAssetBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RequiredAssetBuilder {
    uuid: Option<uuid::Uuid>,
    subjects: Vec<SubjectReference>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl RequiredAssetBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            subjects: Vec::new(),
            title: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for RequiredAssetBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RequiredAssetBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Append one entry to the `subjects` collection.
    pub fn subjects(mut self, v: impl Into<SubjectReference>) -> Self {
        self.subjects.push(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`RequiredAsset`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<RequiredAsset, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(RequiredAsset {
            uuid,
            subjects: self.subjects,
            title: self.title,
            description,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl RequiredAsset {
    /// Return a new builder for this type.
    pub fn builder() -> RequiredAssetBuilder {
        RequiredAssetBuilder::new()
    }
}
///Describes either recommended or an actual plan for addressing the risk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Response {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this remediation elsewhere in this or other OSCAL instances. The locally defined UUID of the risk response can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///Identifies whether this is a recommendation, such as from an assessor or tool, or an actual plan accepted by the system owner.
    pub lifecycle: String,
    ///The title for this response activity.
    pub title: crate::primitives::MarkupLine,
    ///A human-readable description of this response plan.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub origins: Vec<Origin>,
    ///Identifies an asset required to achieve remediation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_assets: Vec<RequiredAsset>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<Task>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Response`].

Construct via [`Response::builder()`], chain setters, then call [`ResponseBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ResponseBuilder {
    uuid: Option<uuid::Uuid>,
    lifecycle: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    origins: Vec<Origin>,
    required_assets: Vec<RequiredAsset>,
    tasks: Vec<Task>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ResponseBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            lifecycle: None,
            title: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            origins: Vec::new(),
            required_assets: Vec::new(),
            tasks: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ResponseBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ResponseBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `lifecycle` field.
    pub fn lifecycle(mut self, v: impl Into<String>) -> Self {
        self.lifecycle = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `origins` collection.
    pub fn origins(mut self, v: impl Into<Origin>) -> Self {
        self.origins.push(v.into());
        self
    }
    ///Append one entry to the `required-assets` collection.
    pub fn required_assets(mut self, v: impl Into<RequiredAsset>) -> Self {
        self.required_assets.push(v.into());
        self
    }
    ///Append one entry to the `tasks` collection.
    pub fn tasks(mut self, v: impl Into<Task>) -> Self {
        self.tasks.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Response`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Response, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let lifecycle = self
            .lifecycle
            .ok_or(BuildError::MissingField("lifecycle"))?;
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(Response {
            uuid,
            lifecycle,
            title,
            description,
            props: self.props,
            links: self.links,
            origins: self.origins,
            required_assets: self.required_assets,
            tasks: self.tasks,
            remarks: self.remarks,
        })
    }
}
impl Response {
    /// Return a new builder for this type.
    pub fn builder() -> ResponseBuilder {
        ResponseBuilder::new()
    }
}
///A partition of an assessment plan or results or a child of another part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentPart {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this part elsewhere in this or other OSCAL instances. The locally defined UUID of the part can be used to reference the data item locally or globally (e.g., in an ported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<uuid::Uuid>,
    ///A textual label that uniquely identifies the part's semantic type.
    pub name: String,
    ///A namespace qualifying the part's name. This allows different organizations to associate distinct semantics with the same name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ns: Option<url::Url>,
    ///A textual label that provides a sub-type or characterization of the part's name. This can be used to further distinguish or discriminate between the semantics of multiple parts of the same control with the same name and ns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    ///A name given to the part, which may be used by a tool for display and navigation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///Permits multiple paragraphs, lists, tables etc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prose: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<AssessmentPart>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
}
/**Builder for [`AssessmentPart`].

Construct via [`AssessmentPart::builder()`], chain setters, then call [`AssessmentPartBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentPartBuilder {
    uuid: Option<uuid::Uuid>,
    name: Option<String>,
    ns: Option<url::Url>,
    class: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    props: Vec<Property>,
    prose: Option<crate::primitives::MarkupMultiline>,
    parts: Vec<AssessmentPart>,
    links: Vec<Link>,
}
impl AssessmentPartBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            name: None,
            ns: None,
            class: None,
            title: None,
            props: Vec::new(),
            prose: None,
            parts: Vec::new(),
            links: Vec::new(),
        }
    }
}
impl Default for AssessmentPartBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentPartBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `name` field.
    pub fn name(mut self, v: impl Into<String>) -> Self {
        self.name = Some(v.into());
        self
    }
    ///Set the `ns` field.
    pub fn ns(mut self, v: impl Into<url::Url>) -> Self {
        self.ns = Some(v.into());
        self
    }
    ///Set the `class` field.
    pub fn class(mut self, v: impl Into<String>) -> Self {
        self.class = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Set the `prose` field.
    pub fn prose(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.prose = Some(v.into());
        self
    }
    ///Append one entry to the `parts` collection.
    pub fn parts(mut self, v: impl Into<AssessmentPart>) -> Self {
        self.parts.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentPart`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentPart, BuildError> {
        let name = self.name.ok_or(BuildError::MissingField("name"))?;
        Ok(AssessmentPart {
            uuid: self.uuid,
            name,
            ns: self.ns,
            class: self.class,
            title: self.title,
            props: self.props,
            prose: self.prose,
            parts: self.parts,
            links: self.links,
        })
    }
}
impl AssessmentPart {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentPartBuilder {
        AssessmentPartBuilder::new()
    }
}
///An annotated, markup-based textual element of a control's or catalog group's definition, or a child of another part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Part {
    ///A unique identifier for the part.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    ///A textual label that uniquely identifies the part's semantic type, which exists in a value space qualified by the ns.
    pub name: String,
    ///An optional namespace qualifying the part's name. This allows different organizations to associate distinct semantics with the same name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ns: Option<url::Url>,
    ///An optional textual providing a sub-type or characterization of the part's name, or a category to which the part belongs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    ///An optional name given to the part, which may be used by a tool for display and navigation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///Permits multiple paragraphs, lists, tables etc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prose: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
}
/**Builder for [`Part`].

Construct via [`Part::builder()`], chain setters, then call [`PartBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct PartBuilder {
    id: Option<String>,
    name: Option<String>,
    ns: Option<url::Url>,
    class: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    props: Vec<Property>,
    prose: Option<crate::primitives::MarkupMultiline>,
    parts: Vec<Part>,
    links: Vec<Link>,
}
impl PartBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            id: None,
            name: None,
            ns: None,
            class: None,
            title: None,
            props: Vec::new(),
            prose: None,
            parts: Vec::new(),
            links: Vec::new(),
        }
    }
}
impl Default for PartBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl PartBuilder {
    ///Set the `id` field.
    pub fn id(mut self, v: impl Into<String>) -> Self {
        self.id = Some(v.into());
        self
    }
    ///Set the `name` field.
    pub fn name(mut self, v: impl Into<String>) -> Self {
        self.name = Some(v.into());
        self
    }
    ///Set the `ns` field.
    pub fn ns(mut self, v: impl Into<url::Url>) -> Self {
        self.ns = Some(v.into());
        self
    }
    ///Set the `class` field.
    pub fn class(mut self, v: impl Into<String>) -> Self {
        self.class = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Set the `prose` field.
    pub fn prose(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.prose = Some(v.into());
        self
    }
    ///Append one entry to the `parts` collection.
    pub fn parts(mut self, v: impl Into<Part>) -> Self {
        self.parts.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Part`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Part, BuildError> {
        let name = self.name.ok_or(BuildError::MissingField("name"))?;
        Ok(Part {
            id: self.id,
            name,
            ns: self.ns,
            class: self.class,
            title: self.title,
            props: self.props,
            prose: self.prose,
            parts: self.parts,
            links: self.links,
        })
    }
}
impl Part {
    /// Return a new builder for this type.
    pub fn builder() -> PartBuilder {
        PartBuilder::new()
    }
}
///Parameters provide a mechanism for the dynamic assignment of value(s) in a control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Parameter {
    ///A unique identifier for the parameter.
    pub id: String,
    ///A textual label that provides a characterization of the type, purpose, use or scope of the parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    ///(deprecated) Another parameter invoking this one. This construct has been deprecated and should not be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depends_on: Option<String>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///A short, placeholder name for the parameter, which can be used as a substitute for a value if no value is assigned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<crate::primitives::MarkupLine>,
    ///Describes the purpose and use of a parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<ParameterConstraint>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guidelines: Vec<ParameterGuideline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select: Option<ParameterSelection>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Parameter`].

Construct via [`Parameter::builder()`], chain setters, then call [`ParameterBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ParameterBuilder {
    id: Option<String>,
    class: Option<String>,
    depends_on: Option<String>,
    props: Vec<Property>,
    links: Vec<Link>,
    label: Option<crate::primitives::MarkupLine>,
    usage: Option<crate::primitives::MarkupMultiline>,
    constraints: Vec<ParameterConstraint>,
    guidelines: Vec<ParameterGuideline>,
    values: Vec<String>,
    select: Option<ParameterSelection>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ParameterBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            id: None,
            class: None,
            depends_on: None,
            props: Vec::new(),
            links: Vec::new(),
            label: None,
            usage: None,
            constraints: Vec::new(),
            guidelines: Vec::new(),
            values: Vec::new(),
            select: None,
            remarks: None,
        }
    }
}
impl Default for ParameterBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ParameterBuilder {
    ///Set the `id` field.
    pub fn id(mut self, v: impl Into<String>) -> Self {
        self.id = Some(v.into());
        self
    }
    ///Set the `class` field.
    pub fn class(mut self, v: impl Into<String>) -> Self {
        self.class = Some(v.into());
        self
    }
    ///Set the `depends-on` field.
    pub fn depends_on(mut self, v: impl Into<String>) -> Self {
        self.depends_on = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `label` field.
    pub fn label(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.label = Some(v.into());
        self
    }
    ///Set the `usage` field.
    pub fn usage(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.usage = Some(v.into());
        self
    }
    ///Append one entry to the `constraints` collection.
    pub fn constraints(mut self, v: impl Into<ParameterConstraint>) -> Self {
        self.constraints.push(v.into());
        self
    }
    ///Append one entry to the `guidelines` collection.
    pub fn guidelines(mut self, v: impl Into<ParameterGuideline>) -> Self {
        self.guidelines.push(v.into());
        self
    }
    ///Append one entry to the `values` collection.
    pub fn values(mut self, v: impl Into<String>) -> Self {
        self.values.push(v.into());
        self
    }
    ///Set the `select` field.
    pub fn select(mut self, v: impl Into<ParameterSelection>) -> Self {
        self.select = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Parameter`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Parameter, BuildError> {
        let id = self.id.ok_or(BuildError::MissingField("id"))?;
        Ok(Parameter {
            id,
            class: self.class,
            depends_on: self.depends_on,
            props: self.props,
            links: self.links,
            label: self.label,
            usage: self.usage,
            constraints: self.constraints,
            guidelines: self.guidelines,
            values: self.values,
            select: self.select,
            remarks: self.remarks,
        })
    }
}
impl Parameter {
    /// Return a new builder for this type.
    pub fn builder() -> ParameterBuilder {
        ParameterBuilder::new()
    }
}
///A test expression which is expected to be evaluated by a tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Test {
    ///A formal (executable) expression of a constraint.
    pub expression: String,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Test`].

Construct via [`Test::builder()`], chain setters, then call [`TestBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct TestBuilder {
    expression: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl TestBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            expression: None,
            remarks: None,
        }
    }
}
impl Default for TestBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl TestBuilder {
    ///Set the `expression` field.
    pub fn expression(mut self, v: impl Into<String>) -> Self {
        self.expression = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Test`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Test, BuildError> {
        let expression = self
            .expression
            .ok_or(BuildError::MissingField("expression"))?;
        Ok(Test {
            expression,
            remarks: self.remarks,
        })
    }
}
impl Test {
    /// Return a new builder for this type.
    pub fn builder() -> TestBuilder {
        TestBuilder::new()
    }
}
///A formal or informal expression of a constraint or test.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ParameterConstraint {
    ///A textual summary of the constraint to be applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///A test expression which is expected to be evaluated by a tool.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tests: Vec<Test>,
}
/**Builder for [`ParameterConstraint`].

Construct via [`ParameterConstraint::builder()`], chain setters, then call [`ParameterConstraintBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ParameterConstraintBuilder {
    description: Option<crate::primitives::MarkupMultiline>,
    tests: Vec<Test>,
}
impl ParameterConstraintBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            description: None,
            tests: Vec::new(),
        }
    }
}
impl Default for ParameterConstraintBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ParameterConstraintBuilder {
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `tests` collection.
    pub fn tests(mut self, v: impl Into<Test>) -> Self {
        self.tests.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ParameterConstraint`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ParameterConstraint, BuildError> {
        Ok(ParameterConstraint {
            description: self.description,
            tests: self.tests,
        })
    }
}
impl ParameterConstraint {
    /// Return a new builder for this type.
    pub fn builder() -> ParameterConstraintBuilder {
        ParameterConstraintBuilder::new()
    }
}
///A prose statement that provides a recommendation for the use of a parameter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ParameterGuideline {
    ///Prose permits multiple paragraphs, lists, tables etc.
    pub prose: crate::primitives::MarkupMultiline,
}
/**Builder for [`ParameterGuideline`].

Construct via [`ParameterGuideline::builder()`], chain setters, then call [`ParameterGuidelineBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ParameterGuidelineBuilder {
    prose: Option<crate::primitives::MarkupMultiline>,
}
impl ParameterGuidelineBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self { prose: None }
    }
}
impl Default for ParameterGuidelineBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ParameterGuidelineBuilder {
    ///Set the `prose` field.
    pub fn prose(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.prose = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ParameterGuideline`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ParameterGuideline, BuildError> {
        let prose = self.prose.ok_or(BuildError::MissingField("prose"))?;
        Ok(ParameterGuideline { prose })
    }
}
impl ParameterGuideline {
    /// Return a new builder for this type.
    pub fn builder() -> ParameterGuidelineBuilder {
        ParameterGuidelineBuilder::new()
    }
}
///Presenting a choice among alternatives.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ParameterSelection {
    ///Describes the number of selections that must occur. Without this setting, only one value should be assumed to be permitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub how_many: Option<String>,
    ///A value selection among several such options.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choice: Vec<crate::primitives::MarkupLine>,
}
/**Builder for [`ParameterSelection`].

Construct via [`ParameterSelection::builder()`], chain setters, then call [`ParameterSelectionBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ParameterSelectionBuilder {
    how_many: Option<String>,
    choice: Vec<crate::primitives::MarkupLine>,
}
impl ParameterSelectionBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            how_many: None,
            choice: Vec::new(),
        }
    }
}
impl Default for ParameterSelectionBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ParameterSelectionBuilder {
    ///Set the `how-many` field.
    pub fn how_many(mut self, v: impl Into<String>) -> Self {
        self.how_many = Some(v.into());
        self
    }
    ///Append one entry to the `choice` collection.
    pub fn choice(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.choice.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ParameterSelection`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ParameterSelection, BuildError> {
        Ok(ParameterSelection {
            how_many: self.how_many,
            choice: self.choice,
        })
    }
}
impl ParameterSelection {
    /// Return a new builder for this type.
    pub fn builder() -> ParameterSelectionBuilder {
        ParameterSelectionBuilder::new()
    }
}
///Include all controls from the imported catalog or profile resources.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct IncludeAll {}
/**Builder for [`IncludeAll`].

Construct via [`IncludeAll::builder()`], chain setters, then call [`IncludeAllBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct IncludeAllBuilder {}
impl IncludeAllBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {}
    }
}
impl Default for IncludeAllBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl IncludeAllBuilder {
    ///Consume the builder and return a fully constructed [`IncludeAll`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<IncludeAll, BuildError> {
        Ok(IncludeAll {})
    }
}
impl IncludeAll {
    /// Return a new builder for this type.
    pub fn builder() -> IncludeAllBuilder {
        IncludeAllBuilder::new()
    }
}
///Selecting a set of controls by matching their IDs with a wildcard pattern.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Matching {
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Matching`].

Construct via [`Matching::builder()`], chain setters, then call [`MatchingBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct MatchingBuilder {
    pattern: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl MatchingBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            pattern: None,
            remarks: None,
        }
    }
}
impl Default for MatchingBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl MatchingBuilder {
    ///Set the `pattern` field.
    pub fn pattern(mut self, v: impl Into<String>) -> Self {
        self.pattern = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Matching`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Matching, BuildError> {
        Ok(Matching {
            pattern: self.pattern,
            remarks: self.remarks,
        })
    }
}
impl Matching {
    /// Return a new builder for this type.
    pub fn builder() -> MatchingBuilder {
        MatchingBuilder::new()
    }
}
///An entry in a sequential list of revisions to the containing document, expected to be in reverse chronological order (i.e. latest first).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Revision {
    ///A name given to the document revision, which may be used by a tool for display and navigation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published: Option<chrono::DateTime<chrono::Utc>>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<chrono::DateTime<chrono::Utc>>,
    ///
    pub version: String,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oscal_version: Option<String>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Revision`].

Construct via [`Revision::builder()`], chain setters, then call [`RevisionBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RevisionBuilder {
    title: Option<crate::primitives::MarkupLine>,
    published: Option<chrono::DateTime<chrono::Utc>>,
    last_modified: Option<chrono::DateTime<chrono::Utc>>,
    version: Option<String>,
    oscal_version: Option<String>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl RevisionBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            title: None,
            published: None,
            last_modified: None,
            version: None,
            oscal_version: None,
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for RevisionBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RevisionBuilder {
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `published` field.
    pub fn published(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.published = Some(v.into());
        self
    }
    ///Set the `last-modified` field.
    pub fn last_modified(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.last_modified = Some(v.into());
        self
    }
    ///Set the `version` field.
    pub fn version(mut self, v: impl Into<String>) -> Self {
        self.version = Some(v.into());
        self
    }
    ///Set the `oscal-version` field.
    pub fn oscal_version(mut self, v: impl Into<String>) -> Self {
        self.oscal_version = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Revision`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Revision, BuildError> {
        let version = self.version.ok_or(BuildError::MissingField("version"))?;
        Ok(Revision {
            title: self.title,
            published: self.published,
            last_modified: self.last_modified,
            version,
            oscal_version: self.oscal_version,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl Revision {
    /// Return a new builder for this type.
    pub fn builder() -> RevisionBuilder {
        RevisionBuilder::new()
    }
}
///Defines a function, which might be assigned to a party in a specific situation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Role {
    ///A unique identifier for the role.
    pub id: String,
    ///A name given to the role, which may be used by a tool for display and navigation.
    pub title: crate::primitives::MarkupLine,
    ///A short common name, abbreviation, or acronym for the role.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    ///A summary of the role's purpose and associated responsibilities.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Role`].

Construct via [`Role::builder()`], chain setters, then call [`RoleBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RoleBuilder {
    id: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    short_name: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl RoleBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            id: None,
            title: None,
            short_name: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for RoleBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RoleBuilder {
    ///Set the `id` field.
    pub fn id(mut self, v: impl Into<String>) -> Self {
        self.id = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `short-name` field.
    pub fn short_name(mut self, v: impl Into<String>) -> Self {
        self.short_name = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Role`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Role, BuildError> {
        let id = self.id.ok_or(BuildError::MissingField("id"))?;
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        Ok(Role {
            id,
            title,
            short_name: self.short_name,
            description: self.description,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl Role {
    /// Return a new builder for this type.
    pub fn builder() -> RoleBuilder {
        RoleBuilder::new()
    }
}
///A physical point of presence, which may be associated with people, organizations, or other concepts within the current or linked OSCAL document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Location {
    ///A unique ID for the location, for reference.
    pub uuid: uuid::Uuid,
    ///A name given to the location, which may be used by a tool for display and navigation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<Address>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub email_addresses: Vec<String>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub telephone_numbers: Vec<TelephoneNumber>,
    ///The uniform resource locator (URL) for a web site or other resource associated with the location.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub urls: Vec<url::Url>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Location`].

Construct via [`Location::builder()`], chain setters, then call [`LocationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct LocationBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    address: Option<Address>,
    email_addresses: Vec<String>,
    telephone_numbers: Vec<TelephoneNumber>,
    urls: Vec<url::Url>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl LocationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            address: None,
            email_addresses: Vec::new(),
            telephone_numbers: Vec::new(),
            urls: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for LocationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl LocationBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `address` field.
    pub fn address(mut self, v: impl Into<Address>) -> Self {
        self.address = Some(v.into());
        self
    }
    ///Append one entry to the `email-addresses` collection.
    pub fn email_addresses(mut self, v: impl Into<String>) -> Self {
        self.email_addresses.push(v.into());
        self
    }
    ///Append one entry to the `telephone-numbers` collection.
    pub fn telephone_numbers(mut self, v: impl Into<TelephoneNumber>) -> Self {
        self.telephone_numbers.push(v.into());
        self
    }
    ///Append one entry to the `urls` collection.
    pub fn urls(mut self, v: impl Into<url::Url>) -> Self {
        self.urls.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Location`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Location, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        Ok(Location {
            uuid,
            title: self.title,
            address: self.address,
            email_addresses: self.email_addresses,
            telephone_numbers: self.telephone_numbers,
            urls: self.urls,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl Location {
    /// Return a new builder for this type.
    pub fn builder() -> LocationBuilder {
        LocationBuilder::new()
    }
}
///An identifier for a person or organization using a designated scheme. e.g. an Open Researcher and Contributor ID (ORCID).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ExternalId {
    ///Indicates the type of external identifier.
    pub scheme: url::Url,
    #[serde(rename = "id", skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
///An organization or person, which may be associated with roles or other concepts within the current or linked OSCAL document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Party {
    ///A unique identifier for the party.
    pub uuid: uuid::Uuid,
    ///A category describing the kind of party the object describes.
    #[serde(rename = "type")]
    pub type_: String,
    ///The full name of the party. This is typically the legal name associated with the party.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    ///A short common name, abbreviation, or acronym for the party.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    ///An identifier for a person or organization using a designated scheme. e.g. an Open Researcher and Contributor ID (ORCID).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub external_ids: Vec<ExternalId>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub email_addresses: Vec<String>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub telephone_numbers: Vec<TelephoneNumber>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<Address>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub location_uuids: Vec<uuid::Uuid>,
    ///A reference to another party by UUID, typically an organization, that this subject is associated with.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub member_of_organizations: Vec<uuid::Uuid>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Party`].

Construct via [`Party::builder()`], chain setters, then call [`PartyBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct PartyBuilder {
    uuid: Option<uuid::Uuid>,
    type_: Option<String>,
    name: Option<String>,
    short_name: Option<String>,
    external_ids: Vec<ExternalId>,
    props: Vec<Property>,
    links: Vec<Link>,
    email_addresses: Vec<String>,
    telephone_numbers: Vec<TelephoneNumber>,
    addresses: Vec<Address>,
    location_uuids: Vec<uuid::Uuid>,
    member_of_organizations: Vec<uuid::Uuid>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl PartyBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            type_: None,
            name: None,
            short_name: None,
            external_ids: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            email_addresses: Vec::new(),
            telephone_numbers: Vec::new(),
            addresses: Vec::new(),
            location_uuids: Vec::new(),
            member_of_organizations: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for PartyBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl PartyBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `name` field.
    pub fn name(mut self, v: impl Into<String>) -> Self {
        self.name = Some(v.into());
        self
    }
    ///Set the `short-name` field.
    pub fn short_name(mut self, v: impl Into<String>) -> Self {
        self.short_name = Some(v.into());
        self
    }
    ///Append one entry to the `external-ids` collection.
    pub fn external_ids(mut self, v: impl Into<ExternalId>) -> Self {
        self.external_ids.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `email-addresses` collection.
    pub fn email_addresses(mut self, v: impl Into<String>) -> Self {
        self.email_addresses.push(v.into());
        self
    }
    ///Append one entry to the `telephone-numbers` collection.
    pub fn telephone_numbers(mut self, v: impl Into<TelephoneNumber>) -> Self {
        self.telephone_numbers.push(v.into());
        self
    }
    ///Append one entry to the `addresses` collection.
    pub fn addresses(mut self, v: impl Into<Address>) -> Self {
        self.addresses.push(v.into());
        self
    }
    ///Append one entry to the `location-uuids` collection.
    pub fn location_uuids(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.location_uuids.push(v.into());
        self
    }
    ///Append one entry to the `member-of-organizations` collection.
    pub fn member_of_organizations(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.member_of_organizations.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Party`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Party, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        Ok(Party {
            uuid,
            type_,
            name: self.name,
            short_name: self.short_name,
            external_ids: self.external_ids,
            props: self.props,
            links: self.links,
            email_addresses: self.email_addresses,
            telephone_numbers: self.telephone_numbers,
            addresses: self.addresses,
            location_uuids: self.location_uuids,
            member_of_organizations: self.member_of_organizations,
            remarks: self.remarks,
        })
    }
}
impl Party {
    /// Return a new builder for this type.
    pub fn builder() -> PartyBuilder {
        PartyBuilder::new()
    }
}
///Provides information about the containing document, and defines concepts that are shared across the document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Metadata {
    ///A name given to the document, which may be used by a tool for display and navigation.
    pub title: crate::primitives::MarkupLine,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published: Option<chrono::DateTime<chrono::Utc>>,
    ///
    pub last_modified: chrono::DateTime<chrono::Utc>,
    ///
    pub version: String,
    ///
    pub oscal_version: String,
    ///An entry in a sequential list of revisions to the containing document, expected to be in reverse chronological order (i.e. latest first).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revisions: Vec<Revision>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub document_ids: Vec<DocumentId>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///Defines a function, which might be assigned to a party in a specific situation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<Role>,
    ///A physical point of presence, which may be associated with people, organizations, or other concepts within the current or linked OSCAL document.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locations: Vec<Location>,
    ///An organization or person, which may be associated with roles or other concepts within the current or linked OSCAL document.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parties: Vec<Party>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_parties: Vec<ResponsibleParty>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Metadata`].

Construct via [`Metadata::builder()`], chain setters, then call [`MetadataBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct MetadataBuilder {
    title: Option<crate::primitives::MarkupLine>,
    published: Option<chrono::DateTime<chrono::Utc>>,
    last_modified: Option<chrono::DateTime<chrono::Utc>>,
    version: Option<String>,
    oscal_version: Option<String>,
    revisions: Vec<Revision>,
    document_ids: Vec<DocumentId>,
    props: Vec<Property>,
    links: Vec<Link>,
    roles: Vec<Role>,
    locations: Vec<Location>,
    parties: Vec<Party>,
    responsible_parties: Vec<ResponsibleParty>,
    actions: Vec<Action>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl MetadataBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            title: None,
            published: None,
            last_modified: None,
            version: None,
            oscal_version: None,
            revisions: Vec::new(),
            document_ids: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            roles: Vec::new(),
            locations: Vec::new(),
            parties: Vec::new(),
            responsible_parties: Vec::new(),
            actions: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for MetadataBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl MetadataBuilder {
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `published` field.
    pub fn published(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.published = Some(v.into());
        self
    }
    ///Set the `last-modified` field.
    pub fn last_modified(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.last_modified = Some(v.into());
        self
    }
    ///Set the `version` field.
    pub fn version(mut self, v: impl Into<String>) -> Self {
        self.version = Some(v.into());
        self
    }
    ///Set the `oscal-version` field.
    pub fn oscal_version(mut self, v: impl Into<String>) -> Self {
        self.oscal_version = Some(v.into());
        self
    }
    ///Append one entry to the `revisions` collection.
    pub fn revisions(mut self, v: impl Into<Revision>) -> Self {
        self.revisions.push(v.into());
        self
    }
    ///Append one entry to the `document-ids` collection.
    pub fn document_ids(mut self, v: impl Into<DocumentId>) -> Self {
        self.document_ids.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `roles` collection.
    pub fn roles(mut self, v: impl Into<Role>) -> Self {
        self.roles.push(v.into());
        self
    }
    ///Append one entry to the `locations` collection.
    pub fn locations(mut self, v: impl Into<Location>) -> Self {
        self.locations.push(v.into());
        self
    }
    ///Append one entry to the `parties` collection.
    pub fn parties(mut self, v: impl Into<Party>) -> Self {
        self.parties.push(v.into());
        self
    }
    ///Append one entry to the `responsible-parties` collection.
    pub fn responsible_parties(mut self, v: impl Into<ResponsibleParty>) -> Self {
        self.responsible_parties.push(v.into());
        self
    }
    ///Append one entry to the `actions` collection.
    pub fn actions(mut self, v: impl Into<Action>) -> Self {
        self.actions.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Metadata`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Metadata, BuildError> {
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        let last_modified = self
            .last_modified
            .ok_or(BuildError::MissingField("last-modified"))?;
        let version = self.version.ok_or(BuildError::MissingField("version"))?;
        let oscal_version = self
            .oscal_version
            .ok_or(BuildError::MissingField("oscal-version"))?;
        Ok(Metadata {
            title,
            published: self.published,
            last_modified,
            version,
            oscal_version,
            revisions: self.revisions,
            document_ids: self.document_ids,
            props: self.props,
            links: self.links,
            roles: self.roles,
            locations: self.locations,
            parties: self.parties,
            responsible_parties: self.responsible_parties,
            actions: self.actions,
            remarks: self.remarks,
        })
    }
}
impl Metadata {
    /// Return a new builder for this type.
    pub fn builder() -> MetadataBuilder {
        MetadataBuilder::new()
    }
}
///An optional citation consisting of end note text using structured markup.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Citation {
    ///A line of citation text.
    pub text: crate::primitives::MarkupLine,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
}
/**Builder for [`Citation`].

Construct via [`Citation::builder()`], chain setters, then call [`CitationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct CitationBuilder {
    text: Option<crate::primitives::MarkupLine>,
    props: Vec<Property>,
    links: Vec<Link>,
}
impl CitationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            text: None,
            props: Vec::new(),
            links: Vec::new(),
        }
    }
}
impl Default for CitationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl CitationBuilder {
    ///Set the `text` field.
    pub fn text(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.text = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Citation`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Citation, BuildError> {
        let text = self.text.ok_or(BuildError::MissingField("text"))?;
        Ok(Citation {
            text,
            props: self.props,
            links: self.links,
        })
    }
}
impl Citation {
    /// Return a new builder for this type.
    pub fn builder() -> CitationBuilder {
        CitationBuilder::new()
    }
}
///A URL-based pointer to an external resource with an optional hash for verification and change detection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Rlink {
    ///A resolvable URL pointing to the referenced resource.
    pub href: crate::primitives::UriReference,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hashes: Vec<OscalHash>,
}
/**Builder for [`Rlink`].

Construct via [`Rlink::builder()`], chain setters, then call [`RlinkBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RlinkBuilder {
    href: Option<crate::primitives::UriReference>,
    media_type: Option<String>,
    hashes: Vec<OscalHash>,
}
impl RlinkBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            href: None,
            media_type: None,
            hashes: Vec::new(),
        }
    }
}
impl Default for RlinkBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RlinkBuilder {
    ///Set the `href` field.
    pub fn href(mut self, v: impl Into<crate::primitives::UriReference>) -> Self {
        self.href = Some(v.into());
        self
    }
    ///Set the `media-type` field.
    pub fn media_type(mut self, v: impl Into<String>) -> Self {
        self.media_type = Some(v.into());
        self
    }
    ///Append one entry to the `hashes` collection.
    pub fn hashes(mut self, v: impl Into<OscalHash>) -> Self {
        self.hashes.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Rlink`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Rlink, BuildError> {
        let href = self.href.ok_or(BuildError::MissingField("href"))?;
        Ok(Rlink {
            href,
            media_type: self.media_type,
            hashes: self.hashes,
        })
    }
}
impl Rlink {
    /// Return a new builder for this type.
    pub fn builder() -> RlinkBuilder {
        RlinkBuilder::new()
    }
}
///A resource encoded using the Base64 alphabet defined by RFC 2045.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Base64 {
    ///Name of the file before it was encoded as Base64 to be embedded in a resource. This is the name that will be assigned to the file when the file is decoded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    #[serde(rename = "value", skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
///A resource associated with content in the containing document instance. A resource may be directly included in the document using base64 encoding or may point to one or more equivalent internet resources.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Resource {
    ///A unique identifier for a resource.
    pub uuid: uuid::Uuid,
    ///An optional name given to the resource, which may be used by a tool for display and navigation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///An optional short summary of the resource used to indicate the purpose of the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub document_ids: Vec<DocumentId>,
    ///An optional citation consisting of end note text using structured markup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citation: Option<Citation>,
    ///A URL-based pointer to an external resource with an optional hash for verification and change detection.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rlinks: Vec<Rlink>,
    ///A resource encoded using the Base64 alphabet defined by RFC 2045.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base64: Option<Base64>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Resource`].

Construct via [`Resource::builder()`], chain setters, then call [`ResourceBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ResourceBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    document_ids: Vec<DocumentId>,
    citation: Option<Citation>,
    rlinks: Vec<Rlink>,
    base64: Option<Base64>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ResourceBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            props: Vec::new(),
            document_ids: Vec::new(),
            citation: None,
            rlinks: Vec::new(),
            base64: None,
            remarks: None,
        }
    }
}
impl Default for ResourceBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ResourceBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `document-ids` collection.
    pub fn document_ids(mut self, v: impl Into<DocumentId>) -> Self {
        self.document_ids.push(v.into());
        self
    }
    ///Set the `citation` field.
    pub fn citation(mut self, v: impl Into<Citation>) -> Self {
        self.citation = Some(v.into());
        self
    }
    ///Append one entry to the `rlinks` collection.
    pub fn rlinks(mut self, v: impl Into<Rlink>) -> Self {
        self.rlinks.push(v.into());
        self
    }
    ///Set the `base64` field.
    pub fn base64(mut self, v: impl Into<Base64>) -> Self {
        self.base64 = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Resource`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Resource, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        Ok(Resource {
            uuid,
            title: self.title,
            description: self.description,
            props: self.props,
            document_ids: self.document_ids,
            citation: self.citation,
            rlinks: self.rlinks,
            base64: self.base64,
            remarks: self.remarks,
        })
    }
}
impl Resource {
    /// Return a new builder for this type.
    pub fn builder() -> ResourceBuilder {
        ResourceBuilder::new()
    }
}
///A collection of resources that may be referenced from within the OSCAL document instance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct BackMatter {
    ///A resource associated with content in the containing document instance. A resource may be directly included in the document using base64 encoding or may point to one or more equivalent internet resources.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<Resource>,
}
/**Builder for [`BackMatter`].

Construct via [`BackMatter::builder()`], chain setters, then call [`BackMatterBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct BackMatterBuilder {
    resources: Vec<Resource>,
}
impl BackMatterBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            resources: Vec::new(),
        }
    }
}
impl Default for BackMatterBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl BackMatterBuilder {
    ///Append one entry to the `resources` collection.
    pub fn resources(mut self, v: impl Into<Resource>) -> Self {
        self.resources.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`BackMatter`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<BackMatter, BuildError> {
        Ok(BackMatter {
            resources: self.resources,
        })
    }
}
impl BackMatter {
    /// Return a new builder for this type.
    pub fn builder() -> BackMatterBuilder {
        BackMatterBuilder::new()
    }
}
///An attribute, characteristic, or quality of the containing object expressed as a namespace qualified name/value pair.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Property {
    ///A textual label, within a namespace, that identifies a specific attribute, characteristic, or quality of the property's containing object.
    pub name: String,
    ///A unique identifier for a property.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<uuid::Uuid>,
    ///A namespace qualifying the property's name. This allows different organizations to associate distinct semantics with the same name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ns: Option<url::Url>,
    ///Indicates the value of the attribute, characteristic, or quality.
    pub value: String,
    ///A textual label that provides a sub-type or characterization of the property's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    ///An identifier for relating distinct sets of properties.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Property`].

Construct via [`Property::builder()`], chain setters, then call [`PropertyBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct PropertyBuilder {
    name: Option<String>,
    uuid: Option<uuid::Uuid>,
    ns: Option<url::Url>,
    value: Option<String>,
    class: Option<String>,
    group: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl PropertyBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            name: None,
            uuid: None,
            ns: None,
            value: None,
            class: None,
            group: None,
            remarks: None,
        }
    }
}
impl Default for PropertyBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl PropertyBuilder {
    ///Set the `name` field.
    pub fn name(mut self, v: impl Into<String>) -> Self {
        self.name = Some(v.into());
        self
    }
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `ns` field.
    pub fn ns(mut self, v: impl Into<url::Url>) -> Self {
        self.ns = Some(v.into());
        self
    }
    ///Set the `value` field.
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = Some(v.into());
        self
    }
    ///Set the `class` field.
    pub fn class(mut self, v: impl Into<String>) -> Self {
        self.class = Some(v.into());
        self
    }
    ///Set the `group` field.
    pub fn group(mut self, v: impl Into<String>) -> Self {
        self.group = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Property`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Property, BuildError> {
        let name = self.name.ok_or(BuildError::MissingField("name"))?;
        let value = self.value.ok_or(BuildError::MissingField("value"))?;
        Ok(Property {
            name,
            uuid: self.uuid,
            ns: self.ns,
            value,
            class: self.class,
            group: self.group,
            remarks: self.remarks,
        })
    }
}
impl Property {
    /// Return a new builder for this type.
    pub fn builder() -> PropertyBuilder {
        PropertyBuilder::new()
    }
}
///A reference to a local or remote resource, that has a specific relation to the containing object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Link {
    ///A resolvable URL reference to a resource.
    pub href: crate::primitives::UriReference,
    ///Describes the type of relationship provided by the link's hypertext reference. This can be an indicator of the link's purpose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rel: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    ///In case where the href points to a back-matter/resource, this value will indicate the URI fragment to append to any rlink associated with the resource. This value MUST be URI encoded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_fragment: Option<String>,
    ///A textual label to associate with the link, which may be used for presentation in a tool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<crate::primitives::MarkupLine>,
}
/**Builder for [`Link`].

Construct via [`Link::builder()`], chain setters, then call [`LinkBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct LinkBuilder {
    href: Option<crate::primitives::UriReference>,
    rel: Option<String>,
    media_type: Option<String>,
    resource_fragment: Option<String>,
    text: Option<crate::primitives::MarkupLine>,
}
impl LinkBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            href: None,
            rel: None,
            media_type: None,
            resource_fragment: None,
            text: None,
        }
    }
}
impl Default for LinkBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl LinkBuilder {
    ///Set the `href` field.
    pub fn href(mut self, v: impl Into<crate::primitives::UriReference>) -> Self {
        self.href = Some(v.into());
        self
    }
    ///Set the `rel` field.
    pub fn rel(mut self, v: impl Into<String>) -> Self {
        self.rel = Some(v.into());
        self
    }
    ///Set the `media-type` field.
    pub fn media_type(mut self, v: impl Into<String>) -> Self {
        self.media_type = Some(v.into());
        self
    }
    ///Set the `resource-fragment` field.
    pub fn resource_fragment(mut self, v: impl Into<String>) -> Self {
        self.resource_fragment = Some(v.into());
        self
    }
    ///Set the `text` field.
    pub fn text(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.text = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Link`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Link, BuildError> {
        let href = self.href.ok_or(BuildError::MissingField("href"))?;
        Ok(Link {
            href,
            rel: self.rel,
            media_type: self.media_type,
            resource_fragment: self.resource_fragment,
            text: self.text,
        })
    }
}
impl Link {
    /// Return a new builder for this type.
    pub fn builder() -> LinkBuilder {
        LinkBuilder::new()
    }
}
///A reference to a set of persons and/or organizations that have responsibility for performing the referenced role in the context of the containing object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ResponsibleParty {
    ///A reference to a role performed by a party.
    pub role_id: String,
    ///
    #[serde(default)]
    pub party_uuids: Vec<uuid::Uuid>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ResponsibleParty`].

Construct via [`ResponsibleParty::builder()`], chain setters, then call [`ResponsiblePartyBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ResponsiblePartyBuilder {
    role_id: Option<String>,
    party_uuids: Vec<uuid::Uuid>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ResponsiblePartyBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            role_id: None,
            party_uuids: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ResponsiblePartyBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ResponsiblePartyBuilder {
    ///Set the `role-id` field.
    pub fn role_id(mut self, v: impl Into<String>) -> Self {
        self.role_id = Some(v.into());
        self
    }
    ///Append one entry to the `party-uuids` collection.
    pub fn party_uuids(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.party_uuids.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ResponsibleParty`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ResponsibleParty, BuildError> {
        let role_id = self.role_id.ok_or(BuildError::MissingField("role-id"))?;
        Ok(ResponsibleParty {
            role_id,
            party_uuids: self.party_uuids,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl ResponsibleParty {
    /// Return a new builder for this type.
    pub fn builder() -> ResponsiblePartyBuilder {
        ResponsiblePartyBuilder::new()
    }
}
///An action applied by a role within a given party to the content.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Action {
    ///A unique identifier that can be used to reference this defined action elsewhere in an OSCAL document. A UUID should be consistently used for a given location across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The date and time when the action occurred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<chrono::DateTime<chrono::Utc>>,
    ///The type of action documented by the assembly, such as an approval.
    #[serde(rename = "type")]
    pub type_: String,
    ///Specifies the action type system used.
    pub system: url::Url,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_parties: Vec<ResponsibleParty>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Action`].

Construct via [`Action::builder()`], chain setters, then call [`ActionBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ActionBuilder {
    uuid: Option<uuid::Uuid>,
    date: Option<chrono::DateTime<chrono::Utc>>,
    type_: Option<String>,
    system: Option<url::Url>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_parties: Vec<ResponsibleParty>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ActionBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            date: None,
            type_: None,
            system: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_parties: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ActionBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ActionBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `date` field.
    pub fn date(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.date = Some(v.into());
        self
    }
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `system` field.
    pub fn system(mut self, v: impl Into<url::Url>) -> Self {
        self.system = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-parties` collection.
    pub fn responsible_parties(mut self, v: impl Into<ResponsibleParty>) -> Self {
        self.responsible_parties.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Action`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Action, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        let system = self.system.ok_or(BuildError::MissingField("system"))?;
        Ok(Action {
            uuid,
            date: self.date,
            type_,
            system,
            props: self.props,
            links: self.links,
            responsible_parties: self.responsible_parties,
            remarks: self.remarks,
        })
    }
}
impl Action {
    /// Return a new builder for this type.
    pub fn builder() -> ActionBuilder {
        ActionBuilder::new()
    }
}
///A reference to a role with responsibility for performing a function relative to the containing object, optionally associated with a set of persons and/or organizations that perform that role.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ResponsibleRole {
    ///A human-oriented identifier reference to a role performed.
    pub role_id: String,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub party_uuids: Vec<uuid::Uuid>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ResponsibleRole`].

Construct via [`ResponsibleRole::builder()`], chain setters, then call [`ResponsibleRoleBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ResponsibleRoleBuilder {
    role_id: Option<String>,
    props: Vec<Property>,
    links: Vec<Link>,
    party_uuids: Vec<uuid::Uuid>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ResponsibleRoleBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            role_id: None,
            props: Vec::new(),
            links: Vec::new(),
            party_uuids: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ResponsibleRoleBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ResponsibleRoleBuilder {
    ///Set the `role-id` field.
    pub fn role_id(mut self, v: impl Into<String>) -> Self {
        self.role_id = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `party-uuids` collection.
    pub fn party_uuids(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.party_uuids.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ResponsibleRole`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ResponsibleRole, BuildError> {
        let role_id = self.role_id.ok_or(BuildError::MissingField("role-id"))?;
        Ok(ResponsibleRole {
            role_id,
            props: self.props,
            links: self.links,
            party_uuids: self.party_uuids,
            remarks: self.remarks,
        })
    }
}
impl ResponsibleRole {
    /// Return a new builder for this type.
    pub fn builder() -> ResponsibleRoleBuilder {
        ResponsibleRoleBuilder::new()
    }
}
///A representation of a cryptographic digest generated over a resource using a specified hash algorithm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct OscalHash {
    ///The digest method by which a hash is derived.
    pub algorithm: String,
    #[serde(rename = "value", skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
///A telephone service number as defined by ITU-T E.164.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct TelephoneNumber {
    ///Indicates the type of phone number.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    #[serde(rename = "number", skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
///A postal address for the location.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Address {
    ///
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub addr_lines: Vec<String>,
    ///City, town or geographical region for the mailing address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    ///State, province or analogous geographical region for a mailing address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    ///Postal or ZIP code for mailing address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    ///The ISO 3166-1 alpha-2 country code for the mailing address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}
/**Builder for [`Address`].

Construct via [`Address::builder()`], chain setters, then call [`AddressBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AddressBuilder {
    type_: Option<String>,
    addr_lines: Vec<String>,
    city: Option<String>,
    state: Option<String>,
    postal_code: Option<String>,
    country: Option<String>,
}
impl AddressBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            type_: None,
            addr_lines: Vec::new(),
            city: None,
            state: None,
            postal_code: None,
            country: None,
        }
    }
}
impl Default for AddressBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AddressBuilder {
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Append one entry to the `addr-lines` collection.
    pub fn addr_lines(mut self, v: impl Into<String>) -> Self {
        self.addr_lines.push(v.into());
        self
    }
    ///Set the `city` field.
    pub fn city(mut self, v: impl Into<String>) -> Self {
        self.city = Some(v.into());
        self
    }
    ///Set the `state` field.
    pub fn state(mut self, v: impl Into<String>) -> Self {
        self.state = Some(v.into());
        self
    }
    ///Set the `postal-code` field.
    pub fn postal_code(mut self, v: impl Into<String>) -> Self {
        self.postal_code = Some(v.into());
        self
    }
    ///Set the `country` field.
    pub fn country(mut self, v: impl Into<String>) -> Self {
        self.country = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Address`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Address, BuildError> {
        Ok(Address {
            type_: self.type_,
            addr_lines: self.addr_lines,
            city: self.city,
            state: self.state,
            postal_code: self.postal_code,
            country: self.country,
        })
    }
}
impl Address {
    /// Return a new builder for this type.
    pub fn builder() -> AddressBuilder {
        AddressBuilder::new()
    }
}
///A document identifier qualified by an identifier scheme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DocumentId {
    ///Qualifies the kind of document identifier using a URI. If the scheme is not provided the value of the element will be interpreted as a string of characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheme: Option<url::Url>,
    #[serde(rename = "identifier", skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
///Describes the operational status of the system component.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SystemComponentStatus {
    ///The operational status.
    pub state: String,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SystemComponentStatus`].

Construct via [`SystemComponentStatus::builder()`], chain setters, then call [`SystemComponentStatusBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SystemComponentStatusBuilder {
    state: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SystemComponentStatusBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            state: None,
            remarks: None,
        }
    }
}
impl Default for SystemComponentStatusBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SystemComponentStatusBuilder {
    ///Set the `state` field.
    pub fn state(mut self, v: impl Into<String>) -> Self {
        self.state = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SystemComponentStatus`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SystemComponentStatus, BuildError> {
        let state = self.state.ok_or(BuildError::MissingField("state"))?;
        Ok(SystemComponentStatus {
            state,
            remarks: self.remarks,
        })
    }
}
impl SystemComponentStatus {
    /// Return a new builder for this type.
    pub fn builder() -> SystemComponentStatusBuilder {
        SystemComponentStatusBuilder::new()
    }
}
///A defined component that can be part of an implemented system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SystemComponent {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this component elsewhere in this or other OSCAL instances. The locally defined UUID of the component can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    #[serde(rename = "type")]
    pub type_: String,
    ///A human readable name for the system component.
    pub title: crate::primitives::MarkupLine,
    ///A description of the component, including information about its function.
    pub description: crate::primitives::MarkupMultiline,
    ///A summary of the technological or business purpose of the component.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///Describes the operational status of the system component.
    pub status: SystemComponentStatus,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protocols: Vec<Protocol>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SystemComponent`].

Construct via [`SystemComponent::builder()`], chain setters, then call [`SystemComponentBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SystemComponentBuilder {
    uuid: Option<uuid::Uuid>,
    type_: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    purpose: Option<crate::primitives::MarkupLine>,
    props: Vec<Property>,
    links: Vec<Link>,
    status: Option<SystemComponentStatus>,
    responsible_roles: Vec<ResponsibleRole>,
    protocols: Vec<Protocol>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SystemComponentBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            type_: None,
            title: None,
            description: None,
            purpose: None,
            props: Vec::new(),
            links: Vec::new(),
            status: None,
            responsible_roles: Vec::new(),
            protocols: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for SystemComponentBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SystemComponentBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Set the `purpose` field.
    pub fn purpose(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.purpose = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `status` field.
    pub fn status(mut self, v: impl Into<SystemComponentStatus>) -> Self {
        self.status = Some(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Append one entry to the `protocols` collection.
    pub fn protocols(mut self, v: impl Into<Protocol>) -> Self {
        self.protocols.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SystemComponent`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SystemComponent, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        let status = self.status.ok_or(BuildError::MissingField("status"))?;
        Ok(SystemComponent {
            uuid,
            type_,
            title,
            description,
            purpose: self.purpose,
            props: self.props,
            links: self.links,
            status,
            responsible_roles: self.responsible_roles,
            protocols: self.protocols,
            remarks: self.remarks,
        })
    }
}
impl SystemComponent {
    /// Return a new builder for this type.
    pub fn builder() -> SystemComponentBuilder {
        SystemComponentBuilder::new()
    }
}
///Information about the protocol used to provide a service.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Protocol {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this service protocol information elsewhere in this or other OSCAL instances. The locally defined UUID of the service protocol can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<uuid::Uuid>,
    ///The common name of the protocol, which should be the appropriate "service name" from the IANA Service Name and Transport Protocol Port Number Registry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    ///A human readable name for the protocol (e.g., Transport Layer Security).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub port_ranges: Vec<PortRange>,
}
/**Builder for [`Protocol`].

Construct via [`Protocol::builder()`], chain setters, then call [`ProtocolBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ProtocolBuilder {
    uuid: Option<uuid::Uuid>,
    name: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    port_ranges: Vec<PortRange>,
}
impl ProtocolBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            name: None,
            title: None,
            port_ranges: Vec::new(),
        }
    }
}
impl Default for ProtocolBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ProtocolBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `name` field.
    pub fn name(mut self, v: impl Into<String>) -> Self {
        self.name = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Append one entry to the `port-ranges` collection.
    pub fn port_ranges(mut self, v: impl Into<PortRange>) -> Self {
        self.port_ranges.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Protocol`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Protocol, BuildError> {
        Ok(Protocol {
            uuid: self.uuid,
            name: self.name,
            title: self.title,
            port_ranges: self.port_ranges,
        })
    }
}
impl Protocol {
    /// Return a new builder for this type.
    pub fn builder() -> ProtocolBuilder {
        ProtocolBuilder::new()
    }
}
///Where applicable this is the transport layer protocol port range an IPv4-based or IPv6-based service uses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct PortRange {
    ///Indicates the starting port number in a port range for a transport layer protocol
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<u64>,
    ///Indicates the ending port number in a port range for a transport layer protocol
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<u64>,
    ///Indicates the transport type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`PortRange`].

Construct via [`PortRange::builder()`], chain setters, then call [`PortRangeBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct PortRangeBuilder {
    start: Option<u64>,
    end: Option<u64>,
    transport: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl PortRangeBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            start: None,
            end: None,
            transport: None,
            remarks: None,
        }
    }
}
impl Default for PortRangeBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl PortRangeBuilder {
    ///Set the `start` field.
    pub fn start(mut self, v: impl Into<u64>) -> Self {
        self.start = Some(v.into());
        self
    }
    ///Set the `end` field.
    pub fn end(mut self, v: impl Into<u64>) -> Self {
        self.end = Some(v.into());
        self
    }
    ///Set the `transport` field.
    pub fn transport(mut self, v: impl Into<String>) -> Self {
        self.transport = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`PortRange`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<PortRange, BuildError> {
        Ok(PortRange {
            start: self.start,
            end: self.end,
            transport: self.transport,
            remarks: self.remarks,
        })
    }
}
impl PortRange {
    /// Return a new builder for this type.
    pub fn builder() -> PortRangeBuilder {
        PortRangeBuilder::new()
    }
}
///Indicates the degree to which the a given control is implemented.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ImplementationStatus {
    ///Identifies the implementation status of the control or control objective.
    pub state: String,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ImplementationStatus`].

Construct via [`ImplementationStatus::builder()`], chain setters, then call [`ImplementationStatusBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ImplementationStatusBuilder {
    state: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ImplementationStatusBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            state: None,
            remarks: None,
        }
    }
}
impl Default for ImplementationStatusBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ImplementationStatusBuilder {
    ///Set the `state` field.
    pub fn state(mut self, v: impl Into<String>) -> Self {
        self.state = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ImplementationStatus`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ImplementationStatus, BuildError> {
        let state = self.state.ok_or(BuildError::MissingField("state"))?;
        Ok(ImplementationStatus {
            state,
            remarks: self.remarks,
        })
    }
}
impl ImplementationStatus {
    /// Return a new builder for this type.
    pub fn builder() -> ImplementationStatusBuilder {
        ImplementationStatusBuilder::new()
    }
}
///A type of user that interacts with the system based on an associated role.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SystemUser {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this user class elsewhere in this or other OSCAL instances. The locally defined UUID of the system user can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///A name given to the user, which may be used by a tool for display and navigation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///A short common name, abbreviation, or acronym for the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    ///A summary of the user's purpose within the system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub role_ids: Vec<String>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authorized_privileges: Vec<AuthorizedPrivilege>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SystemUser`].

Construct via [`SystemUser::builder()`], chain setters, then call [`SystemUserBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SystemUserBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    short_name: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    role_ids: Vec<String>,
    authorized_privileges: Vec<AuthorizedPrivilege>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SystemUserBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            short_name: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            role_ids: Vec::new(),
            authorized_privileges: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for SystemUserBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SystemUserBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `short-name` field.
    pub fn short_name(mut self, v: impl Into<String>) -> Self {
        self.short_name = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `role-ids` collection.
    pub fn role_ids(mut self, v: impl Into<String>) -> Self {
        self.role_ids.push(v.into());
        self
    }
    ///Append one entry to the `authorized-privileges` collection.
    pub fn authorized_privileges(mut self, v: impl Into<AuthorizedPrivilege>) -> Self {
        self.authorized_privileges.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SystemUser`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SystemUser, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        Ok(SystemUser {
            uuid,
            title: self.title,
            short_name: self.short_name,
            description: self.description,
            props: self.props,
            links: self.links,
            role_ids: self.role_ids,
            authorized_privileges: self.authorized_privileges,
            remarks: self.remarks,
        })
    }
}
impl SystemUser {
    /// Return a new builder for this type.
    pub fn builder() -> SystemUserBuilder {
        SystemUserBuilder::new()
    }
}
///Identifies a specific system privilege held by the user, along with an associated description and/or rationale for the privilege.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AuthorizedPrivilege {
    ///A human readable name for the privilege.
    pub title: crate::primitives::MarkupLine,
    ///A summary of the privilege's purpose within the system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default)]
    pub functions_performed: Vec<String>,
}
/**Builder for [`AuthorizedPrivilege`].

Construct via [`AuthorizedPrivilege::builder()`], chain setters, then call [`AuthorizedPrivilegeBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AuthorizedPrivilegeBuilder {
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    functions_performed: Vec<String>,
}
impl AuthorizedPrivilegeBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            functions_performed: Vec::new(),
        }
    }
}
impl Default for AuthorizedPrivilegeBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AuthorizedPrivilegeBuilder {
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `functions-performed` collection.
    pub fn functions_performed(mut self, v: impl Into<String>) -> Self {
        self.functions_performed.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AuthorizedPrivilege`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AuthorizedPrivilege, BuildError> {
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        Ok(AuthorizedPrivilege {
            title,
            description: self.description,
            functions_performed: self.functions_performed,
        })
    }
}
impl AuthorizedPrivilege {
    /// Return a new builder for this type.
    pub fn builder() -> AuthorizedPrivilegeBuilder {
        AuthorizedPrivilegeBuilder::new()
    }
}
///The set of components that are implemented in a given system inventory item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ImplementedComponent {
    ///A machine-oriented identifier reference to a component that is implemented as part of an inventory item.
    pub component_uuid: uuid::Uuid,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_parties: Vec<ResponsibleParty>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ImplementedComponent`].

Construct via [`ImplementedComponent::builder()`], chain setters, then call [`ImplementedComponentBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ImplementedComponentBuilder {
    component_uuid: Option<uuid::Uuid>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_parties: Vec<ResponsibleParty>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ImplementedComponentBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            component_uuid: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_parties: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ImplementedComponentBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ImplementedComponentBuilder {
    ///Set the `component-uuid` field.
    pub fn component_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.component_uuid = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-parties` collection.
    pub fn responsible_parties(mut self, v: impl Into<ResponsibleParty>) -> Self {
        self.responsible_parties.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ImplementedComponent`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ImplementedComponent, BuildError> {
        let component_uuid = self
            .component_uuid
            .ok_or(BuildError::MissingField("component-uuid"))?;
        Ok(ImplementedComponent {
            component_uuid,
            props: self.props,
            links: self.links,
            responsible_parties: self.responsible_parties,
            remarks: self.remarks,
        })
    }
}
impl ImplementedComponent {
    /// Return a new builder for this type.
    pub fn builder() -> ImplementedComponentBuilder {
        ImplementedComponentBuilder::new()
    }
}
///A single managed inventory item within the system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct InventoryItem {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this inventory item elsewhere in this or other OSCAL instances. The locally defined UUID of the inventory item can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///A summary of the inventory item stating its purpose within the system.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_parties: Vec<ResponsibleParty>,
    ///The set of components that are implemented in a given system inventory item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub implemented_components: Vec<ImplementedComponent>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`InventoryItem`].

Construct via [`InventoryItem::builder()`], chain setters, then call [`InventoryItemBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct InventoryItemBuilder {
    uuid: Option<uuid::Uuid>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_parties: Vec<ResponsibleParty>,
    implemented_components: Vec<ImplementedComponent>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl InventoryItemBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_parties: Vec::new(),
            implemented_components: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for InventoryItemBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl InventoryItemBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-parties` collection.
    pub fn responsible_parties(mut self, v: impl Into<ResponsibleParty>) -> Self {
        self.responsible_parties.push(v.into());
        self
    }
    ///Append one entry to the `implemented-components` collection.
    pub fn implemented_components(mut self, v: impl Into<ImplementedComponent>) -> Self {
        self.implemented_components.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`InventoryItem`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<InventoryItem, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(InventoryItem {
            uuid,
            description,
            props: self.props,
            links: self.links,
            responsible_parties: self.responsible_parties,
            implemented_components: self.implemented_components,
            remarks: self.remarks,
        })
    }
}
impl InventoryItem {
    /// Return a new builder for this type.
    pub fn builder() -> InventoryItemBuilder {
        InventoryItemBuilder::new()
    }
}
///Identifies the parameter that will be set by the enclosed value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SetParameter {
    ///
    pub param_id: String,
    ///A parameter value or set of values.
    #[serde(default)]
    pub values: Vec<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SetParameter`].

Construct via [`SetParameter::builder()`], chain setters, then call [`SetParameterBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SetParameterBuilder {
    param_id: Option<String>,
    values: Vec<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SetParameterBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            param_id: None,
            values: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for SetParameterBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SetParameterBuilder {
    ///Set the `param-id` field.
    pub fn param_id(mut self, v: impl Into<String>) -> Self {
        self.param_id = Some(v.into());
        self
    }
    ///Append one entry to the `values` collection.
    pub fn values(mut self, v: impl Into<String>) -> Self {
        self.values.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SetParameter`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SetParameter, BuildError> {
        let param_id = self.param_id.ok_or(BuildError::MissingField("param-id"))?;
        Ok(SetParameter {
            param_id,
            values: self.values,
            remarks: self.remarks,
        })
    }
}
impl SetParameter {
    /// Return a new builder for this type.
    pub fn builder() -> SetParameterBuilder {
        SetParameterBuilder::new()
    }
}
///A human-oriented, globally unique identifier with cross-instance scope that can be used to reference this system identification property elsewhere in this or other OSCAL instances. When referencing an externally defined system identification, the system identification must be used in the context of the external / imported OSCAL instance (e.g., uri-reference). This string should be assigned per-subject, which means it should be consistently used to identify the same system across revisions of the document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SystemId {
    ///Identifies the identification system from which the provided identifier was assigned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier_type: Option<url::Url>,
    #[serde(rename = "id", skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}
///Used to define data objects that are used in the assessment plan, that do not appear in the referenced SSP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentPlanLocalDefinitions {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<SystemComponent>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inventory_items: Vec<InventoryItem>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub users: Vec<SystemUser>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub objectives_and_methods: Vec<LocalObjective>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activities: Vec<Activity>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AssessmentPlanLocalDefinitions`].

Construct via [`AssessmentPlanLocalDefinitions::builder()`], chain setters, then call [`AssessmentPlanLocalDefinitionsBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentPlanLocalDefinitionsBuilder {
    components: Vec<SystemComponent>,
    inventory_items: Vec<InventoryItem>,
    users: Vec<SystemUser>,
    objectives_and_methods: Vec<LocalObjective>,
    activities: Vec<Activity>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AssessmentPlanLocalDefinitionsBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
            inventory_items: Vec::new(),
            users: Vec::new(),
            objectives_and_methods: Vec::new(),
            activities: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for AssessmentPlanLocalDefinitionsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentPlanLocalDefinitionsBuilder {
    ///Append one entry to the `components` collection.
    pub fn components(mut self, v: impl Into<SystemComponent>) -> Self {
        self.components.push(v.into());
        self
    }
    ///Append one entry to the `inventory-items` collection.
    pub fn inventory_items(mut self, v: impl Into<InventoryItem>) -> Self {
        self.inventory_items.push(v.into());
        self
    }
    ///Append one entry to the `users` collection.
    pub fn users(mut self, v: impl Into<SystemUser>) -> Self {
        self.users.push(v.into());
        self
    }
    ///Append one entry to the `objectives-and-methods` collection.
    pub fn objectives_and_methods(mut self, v: impl Into<LocalObjective>) -> Self {
        self.objectives_and_methods.push(v.into());
        self
    }
    ///Append one entry to the `activities` collection.
    pub fn activities(mut self, v: impl Into<Activity>) -> Self {
        self.activities.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentPlanLocalDefinitions`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentPlanLocalDefinitions, BuildError> {
        Ok(AssessmentPlanLocalDefinitions {
            components: self.components,
            inventory_items: self.inventory_items,
            users: self.users,
            objectives_and_methods: self.objectives_and_methods,
            activities: self.activities,
            remarks: self.remarks,
        })
    }
}
impl AssessmentPlanLocalDefinitions {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentPlanLocalDefinitionsBuilder {
        AssessmentPlanLocalDefinitionsBuilder::new()
    }
}
///Used to define various terms and conditions under which an assessment, described by the plan, can be performed. Each child part defines a different type of term or condition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct TermsAndConditions {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<AssessmentPart>,
}
/**Builder for [`TermsAndConditions`].

Construct via [`TermsAndConditions::builder()`], chain setters, then call [`TermsAndConditionsBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct TermsAndConditionsBuilder {
    parts: Vec<AssessmentPart>,
}
impl TermsAndConditionsBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self { parts: Vec::new() }
    }
}
impl Default for TermsAndConditionsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl TermsAndConditionsBuilder {
    ///Append one entry to the `parts` collection.
    pub fn parts(mut self, v: impl Into<AssessmentPart>) -> Self {
        self.parts.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`TermsAndConditions`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<TermsAndConditions, BuildError> {
        Ok(TermsAndConditions { parts: self.parts })
    }
}
impl TermsAndConditions {
    /// Return a new builder for this type.
    pub fn builder() -> TermsAndConditionsBuilder {
        TermsAndConditionsBuilder::new()
    }
}
///An assessment plan, such as those provided by a FedRAMP assessor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentPlan {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this assessment plan in this or other OSCAL instances. The locally defined UUID of the assessment plan can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    pub metadata: Metadata,
    ///
    pub import_ssp: ImportSsp,
    ///Used to define data objects that are used in the assessment plan, that do not appear in the referenced SSP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_definitions: Option<AssessmentPlanLocalDefinitions>,
    ///Used to define various terms and conditions under which an assessment, described by the plan, can be performed. Each child part defines a different type of term or condition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_and_conditions: Option<TermsAndConditions>,
    ///
    pub reviewed_controls: ReviewedControls,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assessment_subjects: Vec<AssessmentSubject>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assessment_assets: Option<AssessmentAssets>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<Task>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_matter: Option<BackMatter>,
}
/**Builder for [`AssessmentPlan`].

Construct via [`AssessmentPlan::builder()`], chain setters, then call [`AssessmentPlanBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentPlanBuilder {
    uuid: Option<uuid::Uuid>,
    metadata: Option<Metadata>,
    import_ssp: Option<ImportSsp>,
    local_definitions: Option<AssessmentPlanLocalDefinitions>,
    terms_and_conditions: Option<TermsAndConditions>,
    reviewed_controls: Option<ReviewedControls>,
    assessment_subjects: Vec<AssessmentSubject>,
    assessment_assets: Option<AssessmentAssets>,
    tasks: Vec<Task>,
    back_matter: Option<BackMatter>,
}
impl AssessmentPlanBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            metadata: None,
            import_ssp: None,
            local_definitions: None,
            terms_and_conditions: None,
            reviewed_controls: None,
            assessment_subjects: Vec::new(),
            assessment_assets: None,
            tasks: Vec::new(),
            back_matter: None,
        }
    }
}
impl Default for AssessmentPlanBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentPlanBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `metadata` field.
    pub fn metadata(mut self, v: impl Into<Metadata>) -> Self {
        self.metadata = Some(v.into());
        self
    }
    ///Set the `import-ssp` field.
    pub fn import_ssp(mut self, v: impl Into<ImportSsp>) -> Self {
        self.import_ssp = Some(v.into());
        self
    }
    ///Set the `local-definitions` field.
    pub fn local_definitions(mut self, v: impl Into<AssessmentPlanLocalDefinitions>) -> Self {
        self.local_definitions = Some(v.into());
        self
    }
    ///Set the `terms-and-conditions` field.
    pub fn terms_and_conditions(mut self, v: impl Into<TermsAndConditions>) -> Self {
        self.terms_and_conditions = Some(v.into());
        self
    }
    ///Set the `reviewed-controls` field.
    pub fn reviewed_controls(mut self, v: impl Into<ReviewedControls>) -> Self {
        self.reviewed_controls = Some(v.into());
        self
    }
    ///Append one entry to the `assessment-subjects` collection.
    pub fn assessment_subjects(mut self, v: impl Into<AssessmentSubject>) -> Self {
        self.assessment_subjects.push(v.into());
        self
    }
    ///Set the `assessment-assets` field.
    pub fn assessment_assets(mut self, v: impl Into<AssessmentAssets>) -> Self {
        self.assessment_assets = Some(v.into());
        self
    }
    ///Append one entry to the `tasks` collection.
    pub fn tasks(mut self, v: impl Into<Task>) -> Self {
        self.tasks.push(v.into());
        self
    }
    ///Set the `back-matter` field.
    pub fn back_matter(mut self, v: impl Into<BackMatter>) -> Self {
        self.back_matter = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentPlan`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentPlan, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let metadata = self.metadata.ok_or(BuildError::MissingField("metadata"))?;
        let import_ssp = self
            .import_ssp
            .ok_or(BuildError::MissingField("import-ssp"))?;
        let reviewed_controls = self
            .reviewed_controls
            .ok_or(BuildError::MissingField("reviewed-controls"))?;
        Ok(AssessmentPlan {
            uuid,
            metadata,
            import_ssp,
            local_definitions: self.local_definitions,
            terms_and_conditions: self.terms_and_conditions,
            reviewed_controls,
            assessment_subjects: self.assessment_subjects,
            assessment_assets: self.assessment_assets,
            tasks: self.tasks,
            back_matter: self.back_matter,
        })
    }
}
impl AssessmentPlan {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentPlanBuilder {
        AssessmentPlanBuilder::new()
    }
}
///Used to define data objects that are used in the assessment plan, that do not appear in the referenced SSP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentResultsLocalDefinitions {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub objectives_and_methods: Vec<LocalObjective>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activities: Vec<Activity>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AssessmentResultsLocalDefinitions`].

Construct via [`AssessmentResultsLocalDefinitions::builder()`], chain setters, then call [`AssessmentResultsLocalDefinitionsBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentResultsLocalDefinitionsBuilder {
    objectives_and_methods: Vec<LocalObjective>,
    activities: Vec<Activity>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AssessmentResultsLocalDefinitionsBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            objectives_and_methods: Vec::new(),
            activities: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for AssessmentResultsLocalDefinitionsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentResultsLocalDefinitionsBuilder {
    ///Append one entry to the `objectives-and-methods` collection.
    pub fn objectives_and_methods(mut self, v: impl Into<LocalObjective>) -> Self {
        self.objectives_and_methods.push(v.into());
        self
    }
    ///Append one entry to the `activities` collection.
    pub fn activities(mut self, v: impl Into<Activity>) -> Self {
        self.activities.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentResultsLocalDefinitions`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentResultsLocalDefinitions, BuildError> {
        Ok(AssessmentResultsLocalDefinitions {
            objectives_and_methods: self.objectives_and_methods,
            activities: self.activities,
            remarks: self.remarks,
        })
    }
}
impl AssessmentResultsLocalDefinitions {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentResultsLocalDefinitionsBuilder {
        AssessmentResultsLocalDefinitionsBuilder::new()
    }
}
///Security assessment results, such as those provided by a FedRAMP assessor in the FedRAMP Security Assessment Report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentResults {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this assessment results instance in this or other OSCAL instances. The locally defined UUID of the assessment result can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    pub metadata: Metadata,
    ///
    pub import_ap: ImportAp,
    ///Used to define data objects that are used in the assessment plan, that do not appear in the referenced SSP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_definitions: Option<AssessmentResultsLocalDefinitions>,
    ///
    #[serde(default)]
    pub results: Vec<OscalResult>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_matter: Option<BackMatter>,
}
/**Builder for [`AssessmentResults`].

Construct via [`AssessmentResults::builder()`], chain setters, then call [`AssessmentResultsBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentResultsBuilder {
    uuid: Option<uuid::Uuid>,
    metadata: Option<Metadata>,
    import_ap: Option<ImportAp>,
    local_definitions: Option<AssessmentResultsLocalDefinitions>,
    results: Vec<OscalResult>,
    back_matter: Option<BackMatter>,
}
impl AssessmentResultsBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            metadata: None,
            import_ap: None,
            local_definitions: None,
            results: Vec::new(),
            back_matter: None,
        }
    }
}
impl Default for AssessmentResultsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentResultsBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `metadata` field.
    pub fn metadata(mut self, v: impl Into<Metadata>) -> Self {
        self.metadata = Some(v.into());
        self
    }
    ///Set the `import-ap` field.
    pub fn import_ap(mut self, v: impl Into<ImportAp>) -> Self {
        self.import_ap = Some(v.into());
        self
    }
    ///Set the `local-definitions` field.
    pub fn local_definitions(mut self, v: impl Into<AssessmentResultsLocalDefinitions>) -> Self {
        self.local_definitions = Some(v.into());
        self
    }
    ///Append one entry to the `results` collection.
    pub fn results(mut self, v: impl Into<OscalResult>) -> Self {
        self.results.push(v.into());
        self
    }
    ///Set the `back-matter` field.
    pub fn back_matter(mut self, v: impl Into<BackMatter>) -> Self {
        self.back_matter = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentResults`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentResults, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let metadata = self.metadata.ok_or(BuildError::MissingField("metadata"))?;
        let import_ap = self
            .import_ap
            .ok_or(BuildError::MissingField("import-ap"))?;
        Ok(AssessmentResults {
            uuid,
            metadata,
            import_ap,
            local_definitions: self.local_definitions,
            results: self.results,
            back_matter: self.back_matter,
        })
    }
}
impl AssessmentResults {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentResultsBuilder {
        AssessmentResultsBuilder::new()
    }
}
///Used to define data objects that are used in the assessment plan, that do not appear in the referenced SSP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct OscalResultLocalDefinitions {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<SystemComponent>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inventory_items: Vec<InventoryItem>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub users: Vec<SystemUser>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assessment_assets: Option<AssessmentAssets>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<Task>,
}
/**Builder for [`OscalResultLocalDefinitions`].

Construct via [`OscalResultLocalDefinitions::builder()`], chain setters, then call [`OscalResultLocalDefinitionsBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct OscalResultLocalDefinitionsBuilder {
    components: Vec<SystemComponent>,
    inventory_items: Vec<InventoryItem>,
    users: Vec<SystemUser>,
    assessment_assets: Option<AssessmentAssets>,
    tasks: Vec<Task>,
}
impl OscalResultLocalDefinitionsBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
            inventory_items: Vec::new(),
            users: Vec::new(),
            assessment_assets: None,
            tasks: Vec::new(),
        }
    }
}
impl Default for OscalResultLocalDefinitionsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl OscalResultLocalDefinitionsBuilder {
    ///Append one entry to the `components` collection.
    pub fn components(mut self, v: impl Into<SystemComponent>) -> Self {
        self.components.push(v.into());
        self
    }
    ///Append one entry to the `inventory-items` collection.
    pub fn inventory_items(mut self, v: impl Into<InventoryItem>) -> Self {
        self.inventory_items.push(v.into());
        self
    }
    ///Append one entry to the `users` collection.
    pub fn users(mut self, v: impl Into<SystemUser>) -> Self {
        self.users.push(v.into());
        self
    }
    ///Set the `assessment-assets` field.
    pub fn assessment_assets(mut self, v: impl Into<AssessmentAssets>) -> Self {
        self.assessment_assets = Some(v.into());
        self
    }
    ///Append one entry to the `tasks` collection.
    pub fn tasks(mut self, v: impl Into<Task>) -> Self {
        self.tasks.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`OscalResultLocalDefinitions`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<OscalResultLocalDefinitions, BuildError> {
        Ok(OscalResultLocalDefinitions {
            components: self.components,
            inventory_items: self.inventory_items,
            users: self.users,
            assessment_assets: self.assessment_assets,
            tasks: self.tasks,
        })
    }
}
impl OscalResultLocalDefinitions {
    /// Return a new builder for this type.
    pub fn builder() -> OscalResultLocalDefinitionsBuilder {
        OscalResultLocalDefinitionsBuilder::new()
    }
}
///A set of textual statements, typically written by the assessor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Attestation {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_parties: Vec<ResponsibleParty>,
    ///
    #[serde(default)]
    pub parts: Vec<AssessmentPart>,
}
/**Builder for [`Attestation`].

Construct via [`Attestation::builder()`], chain setters, then call [`AttestationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AttestationBuilder {
    responsible_parties: Vec<ResponsibleParty>,
    parts: Vec<AssessmentPart>,
}
impl AttestationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            responsible_parties: Vec::new(),
            parts: Vec::new(),
        }
    }
}
impl Default for AttestationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AttestationBuilder {
    ///Append one entry to the `responsible-parties` collection.
    pub fn responsible_parties(mut self, v: impl Into<ResponsibleParty>) -> Self {
        self.responsible_parties.push(v.into());
        self
    }
    ///Append one entry to the `parts` collection.
    pub fn parts(mut self, v: impl Into<AssessmentPart>) -> Self {
        self.parts.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Attestation`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Attestation, BuildError> {
        Ok(Attestation {
            responsible_parties: self.responsible_parties,
            parts: self.parts,
        })
    }
}
impl Attestation {
    /// Return a new builder for this type.
    pub fn builder() -> AttestationBuilder {
        AttestationBuilder::new()
    }
}
///Identifies the result of an action and/or task that occurred as part of executing an assessment plan or an assessment event that occurred in producing the assessment results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentLogEntry {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference an assessment event in this or other OSCAL instances. The locally defined UUID of the assessment log entry can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The title for this event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///A human-readable description of this event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///Identifies the start date and time of an event.
    pub start: chrono::DateTime<chrono::Utc>,
    ///Identifies the end date and time of an event. If the event is a point in time, the start and end will be the same date and time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<chrono::DateTime<chrono::Utc>>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub logged_by: Vec<LoggedBy>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_tasks: Vec<RelatedTask>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AssessmentLogEntry`].

Construct via [`AssessmentLogEntry::builder()`], chain setters, then call [`AssessmentLogEntryBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentLogEntryBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    start: Option<chrono::DateTime<chrono::Utc>>,
    end: Option<chrono::DateTime<chrono::Utc>>,
    props: Vec<Property>,
    links: Vec<Link>,
    logged_by: Vec<LoggedBy>,
    related_tasks: Vec<RelatedTask>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AssessmentLogEntryBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            start: None,
            end: None,
            props: Vec::new(),
            links: Vec::new(),
            logged_by: Vec::new(),
            related_tasks: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for AssessmentLogEntryBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentLogEntryBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Set the `start` field.
    pub fn start(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.start = Some(v.into());
        self
    }
    ///Set the `end` field.
    pub fn end(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.end = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `logged-by` collection.
    pub fn logged_by(mut self, v: impl Into<LoggedBy>) -> Self {
        self.logged_by.push(v.into());
        self
    }
    ///Append one entry to the `related-tasks` collection.
    pub fn related_tasks(mut self, v: impl Into<RelatedTask>) -> Self {
        self.related_tasks.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentLogEntry`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentLogEntry, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let start = self.start.ok_or(BuildError::MissingField("start"))?;
        Ok(AssessmentLogEntry {
            uuid,
            title: self.title,
            description: self.description,
            start,
            end: self.end,
            props: self.props,
            links: self.links,
            logged_by: self.logged_by,
            related_tasks: self.related_tasks,
            remarks: self.remarks,
        })
    }
}
impl AssessmentLogEntry {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentLogEntryBuilder {
        AssessmentLogEntryBuilder::new()
    }
}
///A log of all assessment-related actions taken.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AssessmentLog {
    ///Identifies the result of an action and/or task that occurred as part of executing an assessment plan or an assessment event that occurred in producing the assessment results.
    #[serde(default)]
    pub entries: Vec<AssessmentLogEntry>,
}
/**Builder for [`AssessmentLog`].

Construct via [`AssessmentLog::builder()`], chain setters, then call [`AssessmentLogBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AssessmentLogBuilder {
    entries: Vec<AssessmentLogEntry>,
}
impl AssessmentLogBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}
impl Default for AssessmentLogBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AssessmentLogBuilder {
    ///Append one entry to the `entries` collection.
    pub fn entries(mut self, v: impl Into<AssessmentLogEntry>) -> Self {
        self.entries.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AssessmentLog`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AssessmentLog, BuildError> {
        Ok(AssessmentLog {
            entries: self.entries,
        })
    }
}
impl AssessmentLog {
    /// Return a new builder for this type.
    pub fn builder() -> AssessmentLogBuilder {
        AssessmentLogBuilder::new()
    }
}
///Used by the assessment results and POA&M. In the assessment results, this identifies all of the assessment observations and findings, initial and residual risks, deviations, and disposition. In the POA&M, this identifies initial and residual risks, deviations, and disposition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct OscalResult {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this set of results in this or other OSCAL instances. The locally defined UUID of the assessment result can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///The title for this set of results.
    pub title: crate::primitives::MarkupLine,
    ///A human-readable description of this set of test results.
    pub description: crate::primitives::MarkupMultiline,
    ///Date/time stamp identifying the start of the evidence collection reflected in these results.
    pub start: chrono::DateTime<chrono::Utc>,
    ///Date/time stamp identifying the end of the evidence collection reflected in these results. In a continuous motoring scenario, this may contain the same value as start if appropriate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<chrono::DateTime<chrono::Utc>>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///Used to define data objects that are used in the assessment plan, that do not appear in the referenced SSP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_definitions: Option<OscalResultLocalDefinitions>,
    ///
    pub reviewed_controls: ReviewedControls,
    ///A set of textual statements, typically written by the assessor.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attestations: Vec<Attestation>,
    ///A log of all assessment-related actions taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assessment_log: Option<AssessmentLog>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub observations: Vec<Observation>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub risks: Vec<Risk>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub findings: Vec<Finding>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`OscalResult`].

Construct via [`OscalResult::builder()`], chain setters, then call [`OscalResultBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct OscalResultBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    start: Option<chrono::DateTime<chrono::Utc>>,
    end: Option<chrono::DateTime<chrono::Utc>>,
    props: Vec<Property>,
    links: Vec<Link>,
    local_definitions: Option<OscalResultLocalDefinitions>,
    reviewed_controls: Option<ReviewedControls>,
    attestations: Vec<Attestation>,
    assessment_log: Option<AssessmentLog>,
    observations: Vec<Observation>,
    risks: Vec<Risk>,
    findings: Vec<Finding>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl OscalResultBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            start: None,
            end: None,
            props: Vec::new(),
            links: Vec::new(),
            local_definitions: None,
            reviewed_controls: None,
            attestations: Vec::new(),
            assessment_log: None,
            observations: Vec::new(),
            risks: Vec::new(),
            findings: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for OscalResultBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl OscalResultBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Set the `start` field.
    pub fn start(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.start = Some(v.into());
        self
    }
    ///Set the `end` field.
    pub fn end(mut self, v: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.end = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `local-definitions` field.
    pub fn local_definitions(mut self, v: impl Into<OscalResultLocalDefinitions>) -> Self {
        self.local_definitions = Some(v.into());
        self
    }
    ///Set the `reviewed-controls` field.
    pub fn reviewed_controls(mut self, v: impl Into<ReviewedControls>) -> Self {
        self.reviewed_controls = Some(v.into());
        self
    }
    ///Append one entry to the `attestations` collection.
    pub fn attestations(mut self, v: impl Into<Attestation>) -> Self {
        self.attestations.push(v.into());
        self
    }
    ///Set the `assessment-log` field.
    pub fn assessment_log(mut self, v: impl Into<AssessmentLog>) -> Self {
        self.assessment_log = Some(v.into());
        self
    }
    ///Append one entry to the `observations` collection.
    pub fn observations(mut self, v: impl Into<Observation>) -> Self {
        self.observations.push(v.into());
        self
    }
    ///Append one entry to the `risks` collection.
    pub fn risks(mut self, v: impl Into<Risk>) -> Self {
        self.risks.push(v.into());
        self
    }
    ///Append one entry to the `findings` collection.
    pub fn findings(mut self, v: impl Into<Finding>) -> Self {
        self.findings.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`OscalResult`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<OscalResult, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        let start = self.start.ok_or(BuildError::MissingField("start"))?;
        let reviewed_controls = self
            .reviewed_controls
            .ok_or(BuildError::MissingField("reviewed-controls"))?;
        Ok(OscalResult {
            uuid,
            title,
            description,
            start,
            end: self.end,
            props: self.props,
            links: self.links,
            local_definitions: self.local_definitions,
            reviewed_controls,
            attestations: self.attestations,
            assessment_log: self.assessment_log,
            observations: self.observations,
            risks: self.risks,
            findings: self.findings,
            remarks: self.remarks,
        })
    }
}
impl OscalResult {
    /// Return a new builder for this type.
    pub fn builder() -> OscalResultBuilder {
        OscalResultBuilder::new()
    }
}
///Used by assessment-results to import information about the original plan for assessing the system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ImportAp {
    ///A resolvable URL reference to the assessment plan governing the assessment activities.
    pub href: crate::primitives::UriReference,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ImportAp`].

Construct via [`ImportAp::builder()`], chain setters, then call [`ImportApBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ImportApBuilder {
    href: Option<crate::primitives::UriReference>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ImportApBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            href: None,
            remarks: None,
        }
    }
}
impl Default for ImportApBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ImportApBuilder {
    ///Set the `href` field.
    pub fn href(mut self, v: impl Into<crate::primitives::UriReference>) -> Self {
        self.href = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ImportAp`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ImportAp, BuildError> {
        let href = self.href.ok_or(BuildError::MissingField("href"))?;
        Ok(ImportAp {
            href,
            remarks: self.remarks,
        })
    }
}
impl ImportAp {
    /// Return a new builder for this type.
    pub fn builder() -> ImportApBuilder {
        ImportApBuilder::new()
    }
}
///A structured, organized collection of control information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Catalog {
    ///Provides a globally unique means to identify a given catalog instance.
    pub uuid: uuid::Uuid,
    ///
    pub metadata: Metadata,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<Parameter>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<Control>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_matter: Option<BackMatter>,
}
/**Builder for [`Catalog`].

Construct via [`Catalog::builder()`], chain setters, then call [`CatalogBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct CatalogBuilder {
    uuid: Option<uuid::Uuid>,
    metadata: Option<Metadata>,
    params: Vec<Parameter>,
    controls: Vec<Control>,
    groups: Vec<Group>,
    back_matter: Option<BackMatter>,
}
impl CatalogBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            metadata: None,
            params: Vec::new(),
            controls: Vec::new(),
            groups: Vec::new(),
            back_matter: None,
        }
    }
}
impl Default for CatalogBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl CatalogBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `metadata` field.
    pub fn metadata(mut self, v: impl Into<Metadata>) -> Self {
        self.metadata = Some(v.into());
        self
    }
    ///Append one entry to the `params` collection.
    pub fn params(mut self, v: impl Into<Parameter>) -> Self {
        self.params.push(v.into());
        self
    }
    ///Append one entry to the `controls` collection.
    pub fn controls(mut self, v: impl Into<Control>) -> Self {
        self.controls.push(v.into());
        self
    }
    ///Append one entry to the `groups` collection.
    pub fn groups(mut self, v: impl Into<Group>) -> Self {
        self.groups.push(v.into());
        self
    }
    ///Set the `back-matter` field.
    pub fn back_matter(mut self, v: impl Into<BackMatter>) -> Self {
        self.back_matter = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Catalog`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Catalog, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let metadata = self.metadata.ok_or(BuildError::MissingField("metadata"))?;
        Ok(Catalog {
            uuid,
            metadata,
            params: self.params,
            controls: self.controls,
            groups: self.groups,
            back_matter: self.back_matter,
        })
    }
}
impl Catalog {
    /// Return a new builder for this type.
    pub fn builder() -> CatalogBuilder {
        CatalogBuilder::new()
    }
}
///A group of controls, or of groups of controls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Group {
    ///Identifies the group for the purpose of cross-linking within the defining instance or from other instances that reference the catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    ///A textual label that provides a sub-type or characterization of the group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    ///A name given to the group, which may be used by a tool for display and navigation.
    pub title: crate::primitives::MarkupLine,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<Parameter>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<Control>,
}
/**Builder for [`Group`].

Construct via [`Group::builder()`], chain setters, then call [`GroupBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct GroupBuilder {
    id: Option<String>,
    class: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    params: Vec<Parameter>,
    props: Vec<Property>,
    links: Vec<Link>,
    parts: Vec<Part>,
    groups: Vec<Group>,
    controls: Vec<Control>,
}
impl GroupBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            id: None,
            class: None,
            title: None,
            params: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            parts: Vec::new(),
            groups: Vec::new(),
            controls: Vec::new(),
        }
    }
}
impl Default for GroupBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl GroupBuilder {
    ///Set the `id` field.
    pub fn id(mut self, v: impl Into<String>) -> Self {
        self.id = Some(v.into());
        self
    }
    ///Set the `class` field.
    pub fn class(mut self, v: impl Into<String>) -> Self {
        self.class = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Append one entry to the `params` collection.
    pub fn params(mut self, v: impl Into<Parameter>) -> Self {
        self.params.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `parts` collection.
    pub fn parts(mut self, v: impl Into<Part>) -> Self {
        self.parts.push(v.into());
        self
    }
    ///Append one entry to the `groups` collection.
    pub fn groups(mut self, v: impl Into<Group>) -> Self {
        self.groups.push(v.into());
        self
    }
    ///Append one entry to the `controls` collection.
    pub fn controls(mut self, v: impl Into<Control>) -> Self {
        self.controls.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Group`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Group, BuildError> {
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        Ok(Group {
            id: self.id,
            class: self.class,
            title,
            params: self.params,
            props: self.props,
            links: self.links,
            parts: self.parts,
            groups: self.groups,
            controls: self.controls,
        })
    }
}
impl Group {
    /// Return a new builder for this type.
    pub fn builder() -> GroupBuilder {
        GroupBuilder::new()
    }
}
///A structured object representing a requirement or guideline, which when implemented will reduce an aspect of risk related to an information system and its information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Control {
    ///Identifies a control such that it can be referenced in the defining catalog and other OSCAL instances (e.g., profiles).
    pub id: String,
    ///A textual label that provides a sub-type or characterization of the control.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    ///A name given to the control, which may be used by a tool for display and navigation.
    pub title: crate::primitives::MarkupLine,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<Parameter>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<Control>,
}
/**Builder for [`Control`].

Construct via [`Control::builder()`], chain setters, then call [`ControlBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ControlBuilder {
    id: Option<String>,
    class: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    params: Vec<Parameter>,
    props: Vec<Property>,
    links: Vec<Link>,
    parts: Vec<Part>,
    controls: Vec<Control>,
}
impl ControlBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            id: None,
            class: None,
            title: None,
            params: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            parts: Vec::new(),
            controls: Vec::new(),
        }
    }
}
impl Default for ControlBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ControlBuilder {
    ///Set the `id` field.
    pub fn id(mut self, v: impl Into<String>) -> Self {
        self.id = Some(v.into());
        self
    }
    ///Set the `class` field.
    pub fn class(mut self, v: impl Into<String>) -> Self {
        self.class = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Append one entry to the `params` collection.
    pub fn params(mut self, v: impl Into<Parameter>) -> Self {
        self.params.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `parts` collection.
    pub fn parts(mut self, v: impl Into<Part>) -> Self {
        self.parts.push(v.into());
        self
    }
    ///Append one entry to the `controls` collection.
    pub fn controls(mut self, v: impl Into<Control>) -> Self {
        self.controls.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Control`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Control, BuildError> {
        let id = self.id.ok_or(BuildError::MissingField("id"))?;
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        Ok(Control {
            id,
            class: self.class,
            title,
            params: self.params,
            props: self.props,
            links: self.links,
            parts: self.parts,
            controls: self.controls,
        })
    }
}
impl Control {
    /// Return a new builder for this type.
    pub fn builder() -> ControlBuilder {
        ControlBuilder::new()
    }
}
///A collection of relationship-based control and/or control statement mappings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct MappingCollection {
    ///A globally unique identifier with cross-instance scope for this catalog instance. This UUID should be changed when this document is revised.
    pub uuid: uuid::Uuid,
    ///
    pub metadata: Metadata,
    ///
    pub provenance: MappingProvenance,
    ///
    #[serde(default)]
    pub mappings: Vec<Mapping>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_matter: Option<BackMatter>,
}
/**Builder for [`MappingCollection`].

Construct via [`MappingCollection::builder()`], chain setters, then call [`MappingCollectionBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct MappingCollectionBuilder {
    uuid: Option<uuid::Uuid>,
    metadata: Option<Metadata>,
    provenance: Option<MappingProvenance>,
    mappings: Vec<Mapping>,
    back_matter: Option<BackMatter>,
}
impl MappingCollectionBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            metadata: None,
            provenance: None,
            mappings: Vec::new(),
            back_matter: None,
        }
    }
}
impl Default for MappingCollectionBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl MappingCollectionBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `metadata` field.
    pub fn metadata(mut self, v: impl Into<Metadata>) -> Self {
        self.metadata = Some(v.into());
        self
    }
    ///Set the `provenance` field.
    pub fn provenance(mut self, v: impl Into<MappingProvenance>) -> Self {
        self.provenance = Some(v.into());
        self
    }
    ///Append one entry to the `mappings` collection.
    pub fn mappings(mut self, v: impl Into<Mapping>) -> Self {
        self.mappings.push(v.into());
        self
    }
    ///Set the `back-matter` field.
    pub fn back_matter(mut self, v: impl Into<BackMatter>) -> Self {
        self.back_matter = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`MappingCollection`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<MappingCollection, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let metadata = self.metadata.ok_or(BuildError::MissingField("metadata"))?;
        let provenance = self
            .provenance
            .ok_or(BuildError::MissingField("provenance"))?;
        Ok(MappingCollection {
            uuid,
            metadata,
            provenance,
            mappings: self.mappings,
            back_matter: self.back_matter,
        })
    }
}
impl MappingCollection {
    /// Return a new builder for this type.
    pub fn builder() -> MappingCollectionBuilder {
        MappingCollectionBuilder::new()
    }
}
///A mapping between two target resources.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Mapping {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this mapping definition elsewhere in this or other OSCAL instances. The locally defined UUID of the mapping can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same mapping across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matching_rationale: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    ///
    pub source_resource: MappingResourceReference,
    ///
    pub target_resource: MappingResourceReference,
    ///
    #[serde(default)]
    pub maps: Vec<Map>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mapping_description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_gap_summary: Option<GapSummary>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_gap_summary: Option<GapSummary>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence_score: Option<ConfidenceScore>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<Coverage>,
}
/**Builder for [`Mapping`].

Construct via [`Mapping::builder()`], chain setters, then call [`MappingBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct MappingBuilder {
    uuid: Option<uuid::Uuid>,
    method: Option<String>,
    matching_rationale: Option<String>,
    status: Option<String>,
    source_resource: Option<MappingResourceReference>,
    target_resource: Option<MappingResourceReference>,
    maps: Vec<Map>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
    mapping_description: Option<crate::primitives::MarkupMultiline>,
    source_gap_summary: Option<GapSummary>,
    target_gap_summary: Option<GapSummary>,
    confidence_score: Option<ConfidenceScore>,
    coverage: Option<Coverage>,
}
impl MappingBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            method: None,
            matching_rationale: None,
            status: None,
            source_resource: None,
            target_resource: None,
            maps: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
            mapping_description: None,
            source_gap_summary: None,
            target_gap_summary: None,
            confidence_score: None,
            coverage: None,
        }
    }
}
impl Default for MappingBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl MappingBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `method` field.
    pub fn method(mut self, v: impl Into<String>) -> Self {
        self.method = Some(v.into());
        self
    }
    ///Set the `matching-rationale` field.
    pub fn matching_rationale(mut self, v: impl Into<String>) -> Self {
        self.matching_rationale = Some(v.into());
        self
    }
    ///Set the `status` field.
    pub fn status(mut self, v: impl Into<String>) -> Self {
        self.status = Some(v.into());
        self
    }
    ///Set the `source-resource` field.
    pub fn source_resource(mut self, v: impl Into<MappingResourceReference>) -> Self {
        self.source_resource = Some(v.into());
        self
    }
    ///Set the `target-resource` field.
    pub fn target_resource(mut self, v: impl Into<MappingResourceReference>) -> Self {
        self.target_resource = Some(v.into());
        self
    }
    ///Append one entry to the `maps` collection.
    pub fn maps(mut self, v: impl Into<Map>) -> Self {
        self.maps.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Set the `mapping-description` field.
    pub fn mapping_description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.mapping_description = Some(v.into());
        self
    }
    ///Set the `source-gap-summary` field.
    pub fn source_gap_summary(mut self, v: impl Into<GapSummary>) -> Self {
        self.source_gap_summary = Some(v.into());
        self
    }
    ///Set the `target-gap-summary` field.
    pub fn target_gap_summary(mut self, v: impl Into<GapSummary>) -> Self {
        self.target_gap_summary = Some(v.into());
        self
    }
    ///Set the `confidence-score` field.
    pub fn confidence_score(mut self, v: impl Into<ConfidenceScore>) -> Self {
        self.confidence_score = Some(v.into());
        self
    }
    ///Set the `coverage` field.
    pub fn coverage(mut self, v: impl Into<Coverage>) -> Self {
        self.coverage = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Mapping`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Mapping, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let source_resource = self
            .source_resource
            .ok_or(BuildError::MissingField("source-resource"))?;
        let target_resource = self
            .target_resource
            .ok_or(BuildError::MissingField("target-resource"))?;
        Ok(Mapping {
            uuid,
            method: self.method,
            matching_rationale: self.matching_rationale,
            status: self.status,
            source_resource,
            target_resource,
            maps: self.maps,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
            mapping_description: self.mapping_description,
            source_gap_summary: self.source_gap_summary,
            target_gap_summary: self.target_gap_summary,
            confidence_score: self.confidence_score,
            coverage: self.coverage,
        })
    }
}
impl Mapping {
    /// Return a new builder for this type.
    pub fn builder() -> MappingBuilder {
        MappingBuilder::new()
    }
}
///A relationship-based mapping between a source and target set consisting of members (i.e., controls, control statements) from the respective source and target.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Map {
    ///The unique identifier for the mapping entry.
    pub uuid: uuid::Uuid,
    ///A namespace qualifying the relationship's value. This allows different organizations to associate distinct semantics for relationships with the same name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ns: Option<url::Url>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matching_rationale: Option<String>,
    ///The relationship type for the mapping entry, which describes the relationship between the effective requirements of the specified source and target sets in the context of the matching-rationale method globaly defined in the provenance unless overwritten locally in the map. The relationship type and the matching-rationale must be used together. However, more than one matching-rationale method may apply to a source and target pair.
    pub relationship: String,
    ///
    #[serde(default)]
    pub sources: Vec<MappingItem>,
    ///
    #[serde(default)]
    pub targets: Vec<MappingItem>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub qualifiers: Vec<QualifierItem>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence_score: Option<ConfidenceScore>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<Coverage>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Map`].

Construct via [`Map::builder()`], chain setters, then call [`MapBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct MapBuilder {
    uuid: Option<uuid::Uuid>,
    ns: Option<url::Url>,
    matching_rationale: Option<String>,
    relationship: Option<String>,
    sources: Vec<MappingItem>,
    targets: Vec<MappingItem>,
    qualifiers: Vec<QualifierItem>,
    confidence_score: Option<ConfidenceScore>,
    coverage: Option<Coverage>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl MapBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            ns: None,
            matching_rationale: None,
            relationship: None,
            sources: Vec::new(),
            targets: Vec::new(),
            qualifiers: Vec::new(),
            confidence_score: None,
            coverage: None,
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for MapBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl MapBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `ns` field.
    pub fn ns(mut self, v: impl Into<url::Url>) -> Self {
        self.ns = Some(v.into());
        self
    }
    ///Set the `matching-rationale` field.
    pub fn matching_rationale(mut self, v: impl Into<String>) -> Self {
        self.matching_rationale = Some(v.into());
        self
    }
    ///Set the `relationship` field.
    pub fn relationship(mut self, v: impl Into<String>) -> Self {
        self.relationship = Some(v.into());
        self
    }
    ///Append one entry to the `sources` collection.
    pub fn sources(mut self, v: impl Into<MappingItem>) -> Self {
        self.sources.push(v.into());
        self
    }
    ///Append one entry to the `targets` collection.
    pub fn targets(mut self, v: impl Into<MappingItem>) -> Self {
        self.targets.push(v.into());
        self
    }
    ///Append one entry to the `qualifiers` collection.
    pub fn qualifiers(mut self, v: impl Into<QualifierItem>) -> Self {
        self.qualifiers.push(v.into());
        self
    }
    ///Set the `confidence-score` field.
    pub fn confidence_score(mut self, v: impl Into<ConfidenceScore>) -> Self {
        self.confidence_score = Some(v.into());
        self
    }
    ///Set the `coverage` field.
    pub fn coverage(mut self, v: impl Into<Coverage>) -> Self {
        self.coverage = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Map`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Map, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let relationship = self
            .relationship
            .ok_or(BuildError::MissingField("relationship"))?;
        Ok(Map {
            uuid,
            ns: self.ns,
            matching_rationale: self.matching_rationale,
            relationship,
            sources: self.sources,
            targets: self.targets,
            qualifiers: self.qualifiers,
            confidence_score: self.confidence_score,
            coverage: self.coverage,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl Map {
    /// Return a new builder for this type.
    pub fn builder() -> MapBuilder {
        MapBuilder::new()
    }
}
///A specific edge within a source or target that is the subject of a mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct MappingItem {
    ///The semantic type of the subject.
    #[serde(rename = "type")]
    pub type_: String,
    ///A reference to an identified subject that is of the specified type .
    pub id_ref: String,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`MappingItem`].

Construct via [`MappingItem::builder()`], chain setters, then call [`MappingItemBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct MappingItemBuilder {
    type_: Option<String>,
    id_ref: Option<String>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl MappingItemBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            type_: None,
            id_ref: None,
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for MappingItemBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl MappingItemBuilder {
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `id-ref` field.
    pub fn id_ref(mut self, v: impl Into<String>) -> Self {
        self.id_ref = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`MappingItem`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<MappingItem, BuildError> {
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        let id_ref = self.id_ref.ok_or(BuildError::MissingField("id-ref"))?;
        Ok(MappingItem {
            type_,
            id_ref,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl MappingItem {
    /// Return a new builder for this type.
    pub fn builder() -> MappingItemBuilder {
        MappingItemBuilder::new()
    }
}
///A reference to a resource that is either the source or the target of a mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct MappingResourceReference {
    ///An optional namespace qualifying the resource's type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ns: Option<url::Url>,
    ///The semantic type of the resource.
    #[serde(rename = "type")]
    pub type_: String,
    ///A resolvable URL reference to the base catalog or profile that this profile is tailoring.
    pub href: crate::primitives::UriReference,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`MappingResourceReference`].

Construct via [`MappingResourceReference::builder()`], chain setters, then call [`MappingResourceReferenceBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct MappingResourceReferenceBuilder {
    ns: Option<url::Url>,
    type_: Option<String>,
    href: Option<crate::primitives::UriReference>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl MappingResourceReferenceBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            ns: None,
            type_: None,
            href: None,
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for MappingResourceReferenceBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl MappingResourceReferenceBuilder {
    ///Set the `ns` field.
    pub fn ns(mut self, v: impl Into<url::Url>) -> Self {
        self.ns = Some(v.into());
        self
    }
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `href` field.
    pub fn href(mut self, v: impl Into<crate::primitives::UriReference>) -> Self {
        self.href = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`MappingResourceReference`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<MappingResourceReference, BuildError> {
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        let href = self.href.ok_or(BuildError::MissingField("href"))?;
        Ok(MappingResourceReference {
            ns: self.ns,
            type_,
            href,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl MappingResourceReference {
    /// Return a new builder for this type.
    pub fn builder() -> MappingResourceReferenceBuilder {
        MappingResourceReferenceBuilder::new()
    }
}
///Describes requirements, incompatibilities and gaps that are identified between a target and source in a mapping item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct QualifierItem {
    ///The focus of the qualifier.
    pub subject: String,
    ///The predicate describes how the qualifer applies to the subject.
    pub predicate: String,
    ///The category expresses the resolvable nature of the predicate.
    pub category: String,
    ///Details that outline what requirements must be met, or cannot be met. If the qualifier identifies a gap, this should idenfity the gap, and any incompatibilities.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`QualifierItem`].

Construct via [`QualifierItem::builder()`], chain setters, then call [`QualifierItemBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct QualifierItemBuilder {
    subject: Option<String>,
    predicate: Option<String>,
    category: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl QualifierItemBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            subject: None,
            predicate: None,
            category: None,
            description: None,
            remarks: None,
        }
    }
}
impl Default for QualifierItemBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl QualifierItemBuilder {
    ///Set the `subject` field.
    pub fn subject(mut self, v: impl Into<String>) -> Self {
        self.subject = Some(v.into());
        self
    }
    ///Set the `predicate` field.
    pub fn predicate(mut self, v: impl Into<String>) -> Self {
        self.predicate = Some(v.into());
        self
    }
    ///Set the `category` field.
    pub fn category(mut self, v: impl Into<String>) -> Self {
        self.category = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`QualifierItem`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<QualifierItem, BuildError> {
        let subject = self.subject.ok_or(BuildError::MissingField("subject"))?;
        let predicate = self
            .predicate
            .ok_or(BuildError::MissingField("predicate"))?;
        let category = self.category.ok_or(BuildError::MissingField("category"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(QualifierItem {
            subject,
            predicate,
            category,
            description,
            remarks: self.remarks,
        })
    }
}
impl QualifierItem {
    /// Return a new builder for this type.
    pub fn builder() -> QualifierItemBuilder {
        QualifierItemBuilder::new()
    }
}
///Describes requirements, incompatibilities and gaps that are identified between a target and source in a mapping item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct MappingProvenance {
    ///
    pub method: String,
    ///
    pub matching_rationale: String,
    ///
    pub status: String,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence_score: Option<ConfidenceScore>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<Coverage>,
    ///
    pub mapping_description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_parties: Vec<ResponsibleParty>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`MappingProvenance`].

Construct via [`MappingProvenance::builder()`], chain setters, then call [`MappingProvenanceBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct MappingProvenanceBuilder {
    method: Option<String>,
    matching_rationale: Option<String>,
    status: Option<String>,
    confidence_score: Option<ConfidenceScore>,
    coverage: Option<Coverage>,
    mapping_description: Option<crate::primitives::MarkupMultiline>,
    responsible_parties: Vec<ResponsibleParty>,
    props: Vec<Property>,
    links: Vec<Link>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl MappingProvenanceBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            method: None,
            matching_rationale: None,
            status: None,
            confidence_score: None,
            coverage: None,
            mapping_description: None,
            responsible_parties: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for MappingProvenanceBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl MappingProvenanceBuilder {
    ///Set the `method` field.
    pub fn method(mut self, v: impl Into<String>) -> Self {
        self.method = Some(v.into());
        self
    }
    ///Set the `matching-rationale` field.
    pub fn matching_rationale(mut self, v: impl Into<String>) -> Self {
        self.matching_rationale = Some(v.into());
        self
    }
    ///Set the `status` field.
    pub fn status(mut self, v: impl Into<String>) -> Self {
        self.status = Some(v.into());
        self
    }
    ///Set the `confidence-score` field.
    pub fn confidence_score(mut self, v: impl Into<ConfidenceScore>) -> Self {
        self.confidence_score = Some(v.into());
        self
    }
    ///Set the `coverage` field.
    pub fn coverage(mut self, v: impl Into<Coverage>) -> Self {
        self.coverage = Some(v.into());
        self
    }
    ///Set the `mapping-description` field.
    pub fn mapping_description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.mapping_description = Some(v.into());
        self
    }
    ///Append one entry to the `responsible-parties` collection.
    pub fn responsible_parties(mut self, v: impl Into<ResponsibleParty>) -> Self {
        self.responsible_parties.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`MappingProvenance`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<MappingProvenance, BuildError> {
        let method = self.method.ok_or(BuildError::MissingField("method"))?;
        let matching_rationale = self
            .matching_rationale
            .ok_or(BuildError::MissingField("matching-rationale"))?;
        let status = self.status.ok_or(BuildError::MissingField("status"))?;
        let mapping_description = self
            .mapping_description
            .ok_or(BuildError::MissingField("mapping-description"))?;
        Ok(MappingProvenance {
            method,
            matching_rationale,
            status,
            confidence_score: self.confidence_score,
            coverage: self.coverage,
            mapping_description,
            responsible_parties: self.responsible_parties,
            props: self.props,
            links: self.links,
            remarks: self.remarks,
        })
    }
}
impl MappingProvenance {
    /// Return a new builder for this type.
    pub fn builder() -> MappingProvenanceBuilder {
        MappingProvenanceBuilder::new()
    }
}
///A by-id collection of all controls that were not mapped at all in this mapping-collection. If a control is partially mapped, the parts of the control are not mappable, the gap and discrepancies should be documented in the relationship-gal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct GapSummary {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this mapping gap summary elsewhere in this or other OSCAL instances. The locally defined UUID of the SSP can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance).This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    #[serde(default)]
    pub unmapped_controls: Vec<SelectControlById>,
}
/**Builder for [`GapSummary`].

Construct via [`GapSummary::builder()`], chain setters, then call [`GapSummaryBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct GapSummaryBuilder {
    uuid: Option<uuid::Uuid>,
    unmapped_controls: Vec<SelectControlById>,
}
impl GapSummaryBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            unmapped_controls: Vec::new(),
        }
    }
}
impl Default for GapSummaryBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl GapSummaryBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Append one entry to the `unmapped-controls` collection.
    pub fn unmapped_controls(mut self, v: impl Into<SelectControlById>) -> Self {
        self.unmapped_controls.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`GapSummary`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<GapSummary, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        Ok(GapSummary {
            uuid,
            unmapped_controls: self.unmapped_controls,
        })
    }
}
impl GapSummary {
    /// Return a new builder for this type.
    pub fn builder() -> GapSummaryBuilder {
        GapSummaryBuilder::new()
    }
}
///This records either a string category or a decimal value from 0-1 representing a percentage. Both of these values describe an estimation of the author's confidence that this mapping is correct and accurate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ConfidenceScore {
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentage: Option<f64>,
}
/**Builder for [`ConfidenceScore`].

Construct via [`ConfidenceScore::builder()`], chain setters, then call [`ConfidenceScoreBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ConfidenceScoreBuilder {
    category: Option<String>,
    percentage: Option<f64>,
}
impl ConfidenceScoreBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            category: None,
            percentage: None,
        }
    }
}
impl Default for ConfidenceScoreBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ConfidenceScoreBuilder {
    ///Set the `category` field.
    pub fn category(mut self, v: impl Into<String>) -> Self {
        self.category = Some(v.into());
        self
    }
    ///Set the `percentage` field.
    pub fn percentage(mut self, v: impl Into<f64>) -> Self {
        self.percentage = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ConfidenceScore`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ConfidenceScore, BuildError> {
        Ok(ConfidenceScore {
            category: self.category,
            percentage: self.percentage,
        })
    }
}
impl ConfidenceScore {
    /// Return a new builder for this type.
    pub fn builder() -> ConfidenceScoreBuilder {
        ConfidenceScoreBuilder::new()
    }
}
///A decimal value from 0-1, representing the percentage coverage of the targets by the sources.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Coverage {
    ///The method used to determine the coverage value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation_method: Option<String>,
    #[serde(rename = "target-coverage", skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
}
///Each OSCAL profile is defined by a profile element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Profile {
    ///Provides a globally unique means to identify a given profile instance.
    pub uuid: uuid::Uuid,
    ///
    pub metadata: Metadata,
    ///
    #[serde(default)]
    pub imports: Vec<Import>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merge: Option<Merge>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modify: Option<Modify>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_matter: Option<BackMatter>,
}
/**Builder for [`Profile`].

Construct via [`Profile::builder()`], chain setters, then call [`ProfileBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ProfileBuilder {
    uuid: Option<uuid::Uuid>,
    metadata: Option<Metadata>,
    imports: Vec<Import>,
    merge: Option<Merge>,
    modify: Option<Modify>,
    back_matter: Option<BackMatter>,
}
impl ProfileBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            metadata: None,
            imports: Vec::new(),
            merge: None,
            modify: None,
            back_matter: None,
        }
    }
}
impl Default for ProfileBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ProfileBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `metadata` field.
    pub fn metadata(mut self, v: impl Into<Metadata>) -> Self {
        self.metadata = Some(v.into());
        self
    }
    ///Append one entry to the `imports` collection.
    pub fn imports(mut self, v: impl Into<Import>) -> Self {
        self.imports.push(v.into());
        self
    }
    ///Set the `merge` field.
    pub fn merge(mut self, v: impl Into<Merge>) -> Self {
        self.merge = Some(v.into());
        self
    }
    ///Set the `modify` field.
    pub fn modify(mut self, v: impl Into<Modify>) -> Self {
        self.modify = Some(v.into());
        self
    }
    ///Set the `back-matter` field.
    pub fn back_matter(mut self, v: impl Into<BackMatter>) -> Self {
        self.back_matter = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Profile`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Profile, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let metadata = self.metadata.ok_or(BuildError::MissingField("metadata"))?;
        Ok(Profile {
            uuid,
            metadata,
            imports: self.imports,
            merge: self.merge,
            modify: self.modify,
            back_matter: self.back_matter,
        })
    }
}
impl Profile {
    /// Return a new builder for this type.
    pub fn builder() -> ProfileBuilder {
        ProfileBuilder::new()
    }
}
///Designates a referenced source catalog or profile that provides a source of control information for use in creating a new overlay or baseline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Import {
    ///A resolvable URL reference to the base catalog or profile that this profile is tailoring.
    pub href: crate::primitives::UriReference,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_all: Option<IncludeAll>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub include_controls: Vec<SelectControlById>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_controls: Vec<SelectControlById>,
}
/**Builder for [`Import`].

Construct via [`Import::builder()`], chain setters, then call [`ImportBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ImportBuilder {
    href: Option<crate::primitives::UriReference>,
    include_all: Option<IncludeAll>,
    include_controls: Vec<SelectControlById>,
    exclude_controls: Vec<SelectControlById>,
}
impl ImportBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            href: None,
            include_all: None,
            include_controls: Vec::new(),
            exclude_controls: Vec::new(),
        }
    }
}
impl Default for ImportBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ImportBuilder {
    ///Set the `href` field.
    pub fn href(mut self, v: impl Into<crate::primitives::UriReference>) -> Self {
        self.href = Some(v.into());
        self
    }
    ///Set the `include-all` field.
    pub fn include_all(mut self, v: impl Into<IncludeAll>) -> Self {
        self.include_all = Some(v.into());
        self
    }
    ///Append one entry to the `include-controls` collection.
    pub fn include_controls(mut self, v: impl Into<SelectControlById>) -> Self {
        self.include_controls.push(v.into());
        self
    }
    ///Append one entry to the `exclude-controls` collection.
    pub fn exclude_controls(mut self, v: impl Into<SelectControlById>) -> Self {
        self.exclude_controls.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Import`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Import, BuildError> {
        let href = self.href.ok_or(BuildError::MissingField("href"))?;
        Ok(Import {
            href,
            include_all: self.include_all,
            include_controls: self.include_controls,
            exclude_controls: self.exclude_controls,
        })
    }
}
impl Import {
    /// Return a new builder for this type.
    pub fn builder() -> ImportBuilder {
        ImportBuilder::new()
    }
}
///A Combine element defines how to resolve duplicate instances of the same control (e.g., controls with the same ID).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Combine {
    ///Declare how clashing controls should be handled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
}
/**Builder for [`Combine`].

Construct via [`Combine::builder()`], chain setters, then call [`CombineBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct CombineBuilder {
    method: Option<String>,
}
impl CombineBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self { method: None }
    }
}
impl Default for CombineBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl CombineBuilder {
    ///Set the `method` field.
    pub fn method(mut self, v: impl Into<String>) -> Self {
        self.method = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Combine`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Combine, BuildError> {
        Ok(Combine {
            method: self.method,
        })
    }
}
impl Combine {
    /// Return a new builder for this type.
    pub fn builder() -> CombineBuilder {
        CombineBuilder::new()
    }
}
///Directs that controls appear without any grouping structure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Flat {}
/**Builder for [`Flat`].

Construct via [`Flat::builder()`], chain setters, then call [`FlatBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct FlatBuilder {}
impl FlatBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {}
    }
}
impl Default for FlatBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl FlatBuilder {
    ///Consume the builder and return a fully constructed [`Flat`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Flat, BuildError> {
        Ok(Flat {})
    }
}
impl Flat {
    /// Return a new builder for this type.
    pub fn builder() -> FlatBuilder {
        FlatBuilder::new()
    }
}
///Provides an alternate grouping structure that selected controls will be placed in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Custom {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub insert_controls: Vec<InsertControls>,
}
/**Builder for [`Custom`].

Construct via [`Custom::builder()`], chain setters, then call [`CustomBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct CustomBuilder {
    groups: Vec<Group>,
    insert_controls: Vec<InsertControls>,
}
impl CustomBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            groups: Vec::new(),
            insert_controls: Vec::new(),
        }
    }
}
impl Default for CustomBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl CustomBuilder {
    ///Append one entry to the `groups` collection.
    pub fn groups(mut self, v: impl Into<Group>) -> Self {
        self.groups.push(v.into());
        self
    }
    ///Append one entry to the `insert-controls` collection.
    pub fn insert_controls(mut self, v: impl Into<InsertControls>) -> Self {
        self.insert_controls.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Custom`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Custom, BuildError> {
        Ok(Custom {
            groups: self.groups,
            insert_controls: self.insert_controls,
        })
    }
}
impl Custom {
    /// Return a new builder for this type.
    pub fn builder() -> CustomBuilder {
        CustomBuilder::new()
    }
}
///Provides structuring directives that instruct how controls are organized after profile resolution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Merge {
    ///A Combine element defines how to resolve duplicate instances of the same control (e.g., controls with the same ID).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combine: Option<Combine>,
    ///Directs that controls appear without any grouping structure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flat: Option<Flat>,
    ///Indicates that the controls selected should retain their original grouping as defined in the import source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_is: Option<bool>,
    ///Provides an alternate grouping structure that selected controls will be placed in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom: Option<Custom>,
}
/**Builder for [`Merge`].

Construct via [`Merge::builder()`], chain setters, then call [`MergeBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct MergeBuilder {
    combine: Option<Combine>,
    flat: Option<Flat>,
    as_is: Option<bool>,
    custom: Option<Custom>,
}
impl MergeBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            combine: None,
            flat: None,
            as_is: None,
            custom: None,
        }
    }
}
impl Default for MergeBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl MergeBuilder {
    ///Set the `combine` field.
    pub fn combine(mut self, v: impl Into<Combine>) -> Self {
        self.combine = Some(v.into());
        self
    }
    ///Set the `flat` field.
    pub fn flat(mut self, v: impl Into<Flat>) -> Self {
        self.flat = Some(v.into());
        self
    }
    ///Set the `as-is` field.
    pub fn as_is(mut self, v: impl Into<bool>) -> Self {
        self.as_is = Some(v.into());
        self
    }
    ///Set the `custom` field.
    pub fn custom(mut self, v: impl Into<Custom>) -> Self {
        self.custom = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Merge`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Merge, BuildError> {
        Ok(Merge {
            combine: self.combine,
            flat: self.flat,
            as_is: self.as_is,
            custom: self.custom,
        })
    }
}
impl Merge {
    /// Return a new builder for this type.
    pub fn builder() -> MergeBuilder {
        MergeBuilder::new()
    }
}
///A parameter setting, to be propagated to points of insertion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ModifySetParameter {
    ///An identifier for the parameter.
    pub param_id: String,
    ///A textual label that provides a characterization of the parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    ///**(deprecated)** Another parameter invoking this one. This construct has been deprecated and should not be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depends_on: Option<String>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///A short, placeholder name for the parameter, which can be used as a substitute for a value if no value is assigned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<crate::primitives::MarkupLine>,
    ///Describes the purpose and use of a parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<ParameterConstraint>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guidelines: Vec<ParameterGuideline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select: Option<ParameterSelection>,
}
/**Builder for [`ModifySetParameter`].

Construct via [`ModifySetParameter::builder()`], chain setters, then call [`ModifySetParameterBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ModifySetParameterBuilder {
    param_id: Option<String>,
    class: Option<String>,
    depends_on: Option<String>,
    props: Vec<Property>,
    links: Vec<Link>,
    label: Option<crate::primitives::MarkupLine>,
    usage: Option<crate::primitives::MarkupMultiline>,
    constraints: Vec<ParameterConstraint>,
    guidelines: Vec<ParameterGuideline>,
    values: Vec<String>,
    select: Option<ParameterSelection>,
}
impl ModifySetParameterBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            param_id: None,
            class: None,
            depends_on: None,
            props: Vec::new(),
            links: Vec::new(),
            label: None,
            usage: None,
            constraints: Vec::new(),
            guidelines: Vec::new(),
            values: Vec::new(),
            select: None,
        }
    }
}
impl Default for ModifySetParameterBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ModifySetParameterBuilder {
    ///Set the `param-id` field.
    pub fn param_id(mut self, v: impl Into<String>) -> Self {
        self.param_id = Some(v.into());
        self
    }
    ///Set the `class` field.
    pub fn class(mut self, v: impl Into<String>) -> Self {
        self.class = Some(v.into());
        self
    }
    ///Set the `depends-on` field.
    pub fn depends_on(mut self, v: impl Into<String>) -> Self {
        self.depends_on = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `label` field.
    pub fn label(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.label = Some(v.into());
        self
    }
    ///Set the `usage` field.
    pub fn usage(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.usage = Some(v.into());
        self
    }
    ///Append one entry to the `constraints` collection.
    pub fn constraints(mut self, v: impl Into<ParameterConstraint>) -> Self {
        self.constraints.push(v.into());
        self
    }
    ///Append one entry to the `guidelines` collection.
    pub fn guidelines(mut self, v: impl Into<ParameterGuideline>) -> Self {
        self.guidelines.push(v.into());
        self
    }
    ///Append one entry to the `values` collection.
    pub fn values(mut self, v: impl Into<String>) -> Self {
        self.values.push(v.into());
        self
    }
    ///Set the `select` field.
    pub fn select(mut self, v: impl Into<ParameterSelection>) -> Self {
        self.select = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ModifySetParameter`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ModifySetParameter, BuildError> {
        let param_id = self.param_id.ok_or(BuildError::MissingField("param-id"))?;
        Ok(ModifySetParameter {
            param_id,
            class: self.class,
            depends_on: self.depends_on,
            props: self.props,
            links: self.links,
            label: self.label,
            usage: self.usage,
            constraints: self.constraints,
            guidelines: self.guidelines,
            values: self.values,
            select: self.select,
        })
    }
}
impl ModifySetParameter {
    /// Return a new builder for this type.
    pub fn builder() -> ModifySetParameterBuilder {
        ModifySetParameterBuilder::new()
    }
}
///Specifies objects to be removed from a control based on specific aspects of the object that must all match.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Remove {
    ///Identify items remove by matching their assigned name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_name: Option<String>,
    ///Identify items to remove by matching their class.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_class: Option<String>,
    ///Identify items to remove indicated by their id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_id: Option<String>,
    ///Identify items to remove by the name of the item's information object name, e.g. prop or link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_item_name: Option<String>,
    ///Identify items to remove by the item's ns, which is the namespace associated with a part, or prop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_ns: Option<url::Url>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Remove`].

Construct via [`Remove::builder()`], chain setters, then call [`RemoveBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RemoveBuilder {
    by_name: Option<String>,
    by_class: Option<String>,
    by_id: Option<String>,
    by_item_name: Option<String>,
    by_ns: Option<url::Url>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl RemoveBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            by_name: None,
            by_class: None,
            by_id: None,
            by_item_name: None,
            by_ns: None,
            remarks: None,
        }
    }
}
impl Default for RemoveBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RemoveBuilder {
    ///Set the `by-name` field.
    pub fn by_name(mut self, v: impl Into<String>) -> Self {
        self.by_name = Some(v.into());
        self
    }
    ///Set the `by-class` field.
    pub fn by_class(mut self, v: impl Into<String>) -> Self {
        self.by_class = Some(v.into());
        self
    }
    ///Set the `by-id` field.
    pub fn by_id(mut self, v: impl Into<String>) -> Self {
        self.by_id = Some(v.into());
        self
    }
    ///Set the `by-item-name` field.
    pub fn by_item_name(mut self, v: impl Into<String>) -> Self {
        self.by_item_name = Some(v.into());
        self
    }
    ///Set the `by-ns` field.
    pub fn by_ns(mut self, v: impl Into<url::Url>) -> Self {
        self.by_ns = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Remove`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Remove, BuildError> {
        Ok(Remove {
            by_name: self.by_name,
            by_class: self.by_class,
            by_id: self.by_id,
            by_item_name: self.by_item_name,
            by_ns: self.by_ns,
            remarks: self.remarks,
        })
    }
}
impl Remove {
    /// Return a new builder for this type.
    pub fn builder() -> RemoveBuilder {
        RemoveBuilder::new()
    }
}
///Specifies contents to be added into controls, in resolution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Add {
    ///Where to add the new content with respect to the targeted element (beside it or inside it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<String>,
    ///Target location of the addition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_id: Option<String>,
    ///A name given to the control, which may be used by a tool for display and navigation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<Parameter>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>,
}
/**Builder for [`Add`].

Construct via [`Add::builder()`], chain setters, then call [`AddBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AddBuilder {
    position: Option<String>,
    by_id: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    params: Vec<Parameter>,
    props: Vec<Property>,
    links: Vec<Link>,
    parts: Vec<Part>,
}
impl AddBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            position: None,
            by_id: None,
            title: None,
            params: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            parts: Vec::new(),
        }
    }
}
impl Default for AddBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AddBuilder {
    ///Set the `position` field.
    pub fn position(mut self, v: impl Into<String>) -> Self {
        self.position = Some(v.into());
        self
    }
    ///Set the `by-id` field.
    pub fn by_id(mut self, v: impl Into<String>) -> Self {
        self.by_id = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Append one entry to the `params` collection.
    pub fn params(mut self, v: impl Into<Parameter>) -> Self {
        self.params.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `parts` collection.
    pub fn parts(mut self, v: impl Into<Part>) -> Self {
        self.parts.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Add`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Add, BuildError> {
        Ok(Add {
            position: self.position,
            by_id: self.by_id,
            title: self.title,
            params: self.params,
            props: self.props,
            links: self.links,
            parts: self.parts,
        })
    }
}
impl Add {
    /// Return a new builder for this type.
    pub fn builder() -> AddBuilder {
        AddBuilder::new()
    }
}
///Specifies changes to be made to an included control when a profile is resolved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Alter {
    ///
    pub control_id: String,
    ///Specifies objects to be removed from a control based on specific aspects of the object that must all match.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removes: Vec<Remove>,
    ///Specifies contents to be added into controls, in resolution.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub adds: Vec<Add>,
}
/**Builder for [`Alter`].

Construct via [`Alter::builder()`], chain setters, then call [`AlterBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AlterBuilder {
    control_id: Option<String>,
    removes: Vec<Remove>,
    adds: Vec<Add>,
}
impl AlterBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            control_id: None,
            removes: Vec::new(),
            adds: Vec::new(),
        }
    }
}
impl Default for AlterBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AlterBuilder {
    ///Set the `control-id` field.
    pub fn control_id(mut self, v: impl Into<String>) -> Self {
        self.control_id = Some(v.into());
        self
    }
    ///Append one entry to the `removes` collection.
    pub fn removes(mut self, v: impl Into<Remove>) -> Self {
        self.removes.push(v.into());
        self
    }
    ///Append one entry to the `adds` collection.
    pub fn adds(mut self, v: impl Into<Add>) -> Self {
        self.adds.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Alter`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Alter, BuildError> {
        let control_id = self
            .control_id
            .ok_or(BuildError::MissingField("control-id"))?;
        Ok(Alter {
            control_id,
            removes: self.removes,
            adds: self.adds,
        })
    }
}
impl Alter {
    /// Return a new builder for this type.
    pub fn builder() -> AlterBuilder {
        AlterBuilder::new()
    }
}
///Set parameters or amend controls in resolution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Modify {
    ///A parameter setting, to be propagated to points of insertion.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub set_parameters: Vec<ModifySetParameter>,
    ///Specifies changes to be made to an included control when a profile is resolved.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alters: Vec<Alter>,
}
/**Builder for [`Modify`].

Construct via [`Modify::builder()`], chain setters, then call [`ModifyBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ModifyBuilder {
    set_parameters: Vec<ModifySetParameter>,
    alters: Vec<Alter>,
}
impl ModifyBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            set_parameters: Vec::new(),
            alters: Vec::new(),
        }
    }
}
impl Default for ModifyBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ModifyBuilder {
    ///Append one entry to the `set-parameters` collection.
    pub fn set_parameters(mut self, v: impl Into<ModifySetParameter>) -> Self {
        self.set_parameters.push(v.into());
        self
    }
    ///Append one entry to the `alters` collection.
    pub fn alters(mut self, v: impl Into<Alter>) -> Self {
        self.alters.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Modify`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Modify, BuildError> {
        Ok(Modify {
            set_parameters: self.set_parameters,
            alters: self.alters,
        })
    }
}
impl Modify {
    /// Return a new builder for this type.
    pub fn builder() -> ModifyBuilder {
        ModifyBuilder::new()
    }
}
///Specifies which controls to use in the containing context.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct InsertControls {
    ///A designation of how a selection of controls in a profile is to be ordered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_all: Option<IncludeAll>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub include_controls: Vec<SelectControlById>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_controls: Vec<SelectControlById>,
}
/**Builder for [`InsertControls`].

Construct via [`InsertControls::builder()`], chain setters, then call [`InsertControlsBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct InsertControlsBuilder {
    order: Option<String>,
    include_all: Option<IncludeAll>,
    include_controls: Vec<SelectControlById>,
    exclude_controls: Vec<SelectControlById>,
}
impl InsertControlsBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            order: None,
            include_all: None,
            include_controls: Vec::new(),
            exclude_controls: Vec::new(),
        }
    }
}
impl Default for InsertControlsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl InsertControlsBuilder {
    ///Set the `order` field.
    pub fn order(mut self, v: impl Into<String>) -> Self {
        self.order = Some(v.into());
        self
    }
    ///Set the `include-all` field.
    pub fn include_all(mut self, v: impl Into<IncludeAll>) -> Self {
        self.include_all = Some(v.into());
        self
    }
    ///Append one entry to the `include-controls` collection.
    pub fn include_controls(mut self, v: impl Into<SelectControlById>) -> Self {
        self.include_controls.push(v.into());
        self
    }
    ///Append one entry to the `exclude-controls` collection.
    pub fn exclude_controls(mut self, v: impl Into<SelectControlById>) -> Self {
        self.exclude_controls.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`InsertControls`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<InsertControls, BuildError> {
        Ok(InsertControls {
            order: self.order,
            include_all: self.include_all,
            include_controls: self.include_controls,
            exclude_controls: self.exclude_controls,
        })
    }
}
impl InsertControls {
    /// Return a new builder for this type.
    pub fn builder() -> InsertControlsBuilder {
        InsertControlsBuilder::new()
    }
}
///A collection of component descriptions, which may optionally be grouped by capability.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ComponentDefinition {
    ///Provides a globally unique means to identify a given component definition instance.
    pub uuid: uuid::Uuid,
    ///
    pub metadata: Metadata,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub import_component_definitions: Vec<ImportComponentDefinition>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<DefinedComponent>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<Capability>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_matter: Option<BackMatter>,
}
/**Builder for [`ComponentDefinition`].

Construct via [`ComponentDefinition::builder()`], chain setters, then call [`ComponentDefinitionBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ComponentDefinitionBuilder {
    uuid: Option<uuid::Uuid>,
    metadata: Option<Metadata>,
    import_component_definitions: Vec<ImportComponentDefinition>,
    components: Vec<DefinedComponent>,
    capabilities: Vec<Capability>,
    back_matter: Option<BackMatter>,
}
impl ComponentDefinitionBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            metadata: None,
            import_component_definitions: Vec::new(),
            components: Vec::new(),
            capabilities: Vec::new(),
            back_matter: None,
        }
    }
}
impl Default for ComponentDefinitionBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ComponentDefinitionBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `metadata` field.
    pub fn metadata(mut self, v: impl Into<Metadata>) -> Self {
        self.metadata = Some(v.into());
        self
    }
    ///Append one entry to the `import-component-definitions` collection.
    pub fn import_component_definitions(mut self, v: impl Into<ImportComponentDefinition>) -> Self {
        self.import_component_definitions.push(v.into());
        self
    }
    ///Append one entry to the `components` collection.
    pub fn components(mut self, v: impl Into<DefinedComponent>) -> Self {
        self.components.push(v.into());
        self
    }
    ///Append one entry to the `capabilities` collection.
    pub fn capabilities(mut self, v: impl Into<Capability>) -> Self {
        self.capabilities.push(v.into());
        self
    }
    ///Set the `back-matter` field.
    pub fn back_matter(mut self, v: impl Into<BackMatter>) -> Self {
        self.back_matter = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ComponentDefinition`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ComponentDefinition, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let metadata = self.metadata.ok_or(BuildError::MissingField("metadata"))?;
        Ok(ComponentDefinition {
            uuid,
            metadata,
            import_component_definitions: self.import_component_definitions,
            components: self.components,
            capabilities: self.capabilities,
            back_matter: self.back_matter,
        })
    }
}
impl ComponentDefinition {
    /// Return a new builder for this type.
    pub fn builder() -> ComponentDefinitionBuilder {
        ComponentDefinitionBuilder::new()
    }
}
///Loads a component definition from another resource.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ImportComponentDefinition {
    ///A link to a resource that defines a set of components and/or capabilities to import into this collection.
    pub href: crate::primitives::UriReference,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ImportComponentDefinition`].

Construct via [`ImportComponentDefinition::builder()`], chain setters, then call [`ImportComponentDefinitionBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ImportComponentDefinitionBuilder {
    href: Option<crate::primitives::UriReference>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ImportComponentDefinitionBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            href: None,
            remarks: None,
        }
    }
}
impl Default for ImportComponentDefinitionBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ImportComponentDefinitionBuilder {
    ///Set the `href` field.
    pub fn href(mut self, v: impl Into<crate::primitives::UriReference>) -> Self {
        self.href = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ImportComponentDefinition`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ImportComponentDefinition, BuildError> {
        let href = self.href.ok_or(BuildError::MissingField("href"))?;
        Ok(ImportComponentDefinition {
            href,
            remarks: self.remarks,
        })
    }
}
impl ImportComponentDefinition {
    /// Return a new builder for this type.
    pub fn builder() -> ImportComponentDefinitionBuilder {
        ImportComponentDefinitionBuilder::new()
    }
}
///A defined component that can be part of an implemented system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DefinedComponent {
    ///Provides a globally unique means to identify a given component.
    pub uuid: uuid::Uuid,
    ///
    #[serde(rename = "type")]
    pub type_: String,
    ///A human readable name for the component.
    pub title: crate::primitives::MarkupLine,
    ///A description of the component, including information about its function.
    pub description: crate::primitives::MarkupMultiline,
    ///A summary of the technological or business purpose of the component.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protocols: Vec<Protocol>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub control_implementations: Vec<ControlImplementation>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`DefinedComponent`].

Construct via [`DefinedComponent::builder()`], chain setters, then call [`DefinedComponentBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct DefinedComponentBuilder {
    uuid: Option<uuid::Uuid>,
    type_: Option<String>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    purpose: Option<crate::primitives::MarkupLine>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_roles: Vec<ResponsibleRole>,
    protocols: Vec<Protocol>,
    control_implementations: Vec<ControlImplementation>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl DefinedComponentBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            type_: None,
            title: None,
            description: None,
            purpose: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_roles: Vec::new(),
            protocols: Vec::new(),
            control_implementations: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for DefinedComponentBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl DefinedComponentBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `type` field.
    pub fn type_(mut self, v: impl Into<String>) -> Self {
        self.type_ = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Set the `purpose` field.
    pub fn purpose(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.purpose = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Append one entry to the `protocols` collection.
    pub fn protocols(mut self, v: impl Into<Protocol>) -> Self {
        self.protocols.push(v.into());
        self
    }
    ///Append one entry to the `control-implementations` collection.
    pub fn control_implementations(mut self, v: impl Into<ControlImplementation>) -> Self {
        self.control_implementations.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`DefinedComponent`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<DefinedComponent, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let type_ = self.type_.ok_or(BuildError::MissingField("type"))?;
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(DefinedComponent {
            uuid,
            type_,
            title,
            description,
            purpose: self.purpose,
            props: self.props,
            links: self.links,
            responsible_roles: self.responsible_roles,
            protocols: self.protocols,
            control_implementations: self.control_implementations,
            remarks: self.remarks,
        })
    }
}
impl DefinedComponent {
    /// Return a new builder for this type.
    pub fn builder() -> DefinedComponentBuilder {
        DefinedComponentBuilder::new()
    }
}
///A grouping of other components and/or capabilities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Capability {
    ///Provides a globally unique means to identify a given capability.
    pub uuid: uuid::Uuid,
    ///The capability's human-readable name.
    pub name: String,
    ///A summary of the capability.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub incorporates_components: Vec<IncorporatesComponent>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub control_implementations: Vec<ControlImplementation>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Capability`].

Construct via [`Capability::builder()`], chain setters, then call [`CapabilityBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct CapabilityBuilder {
    uuid: Option<uuid::Uuid>,
    name: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    incorporates_components: Vec<IncorporatesComponent>,
    control_implementations: Vec<ControlImplementation>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl CapabilityBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            name: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            incorporates_components: Vec::new(),
            control_implementations: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for CapabilityBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl CapabilityBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `name` field.
    pub fn name(mut self, v: impl Into<String>) -> Self {
        self.name = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `incorporates-components` collection.
    pub fn incorporates_components(mut self, v: impl Into<IncorporatesComponent>) -> Self {
        self.incorporates_components.push(v.into());
        self
    }
    ///Append one entry to the `control-implementations` collection.
    pub fn control_implementations(mut self, v: impl Into<ControlImplementation>) -> Self {
        self.control_implementations.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Capability`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Capability, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let name = self.name.ok_or(BuildError::MissingField("name"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(Capability {
            uuid,
            name,
            description,
            props: self.props,
            links: self.links,
            incorporates_components: self.incorporates_components,
            control_implementations: self.control_implementations,
            remarks: self.remarks,
        })
    }
}
impl Capability {
    /// Return a new builder for this type.
    pub fn builder() -> CapabilityBuilder {
        CapabilityBuilder::new()
    }
}
///The collection of components comprising this capability.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct IncorporatesComponent {
    ///A machine-oriented identifier reference to a component.
    pub component_uuid: uuid::Uuid,
    ///A description of the component, including information about its function.
    pub description: crate::primitives::MarkupMultiline,
}
/**Builder for [`IncorporatesComponent`].

Construct via [`IncorporatesComponent::builder()`], chain setters, then call [`IncorporatesComponentBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct IncorporatesComponentBuilder {
    component_uuid: Option<uuid::Uuid>,
    description: Option<crate::primitives::MarkupMultiline>,
}
impl IncorporatesComponentBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            component_uuid: None,
            description: None,
        }
    }
}
impl Default for IncorporatesComponentBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl IncorporatesComponentBuilder {
    ///Set the `component-uuid` field.
    pub fn component_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.component_uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`IncorporatesComponent`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<IncorporatesComponent, BuildError> {
        let component_uuid = self
            .component_uuid
            .ok_or(BuildError::MissingField("component-uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(IncorporatesComponent {
            component_uuid,
            description,
        })
    }
}
impl IncorporatesComponent {
    /// Return a new builder for this type.
    pub fn builder() -> IncorporatesComponentBuilder {
        IncorporatesComponentBuilder::new()
    }
}
///Defines how the component or capability supports a set of controls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ControlImplementation {
    ///Provides a means to identify a set of control implementations that are supported by a given component or capability.
    pub uuid: uuid::Uuid,
    ///A reference to an OSCAL catalog or profile providing the referenced control or subcontrol definition.
    pub source: crate::primitives::UriReference,
    ///A description of how the specified set of controls are implemented for the containing component or capability.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub set_parameters: Vec<SetParameter>,
    ///
    #[serde(default)]
    pub implemented_requirements: Vec<ImplementedRequirement>,
}
/**Builder for [`ControlImplementation`].

Construct via [`ControlImplementation::builder()`], chain setters, then call [`ControlImplementationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ControlImplementationBuilder {
    uuid: Option<uuid::Uuid>,
    source: Option<crate::primitives::UriReference>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    set_parameters: Vec<SetParameter>,
    implemented_requirements: Vec<ImplementedRequirement>,
}
impl ControlImplementationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            source: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            set_parameters: Vec::new(),
            implemented_requirements: Vec::new(),
        }
    }
}
impl Default for ControlImplementationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ControlImplementationBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `source` field.
    pub fn source(mut self, v: impl Into<crate::primitives::UriReference>) -> Self {
        self.source = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `set-parameters` collection.
    pub fn set_parameters(mut self, v: impl Into<SetParameter>) -> Self {
        self.set_parameters.push(v.into());
        self
    }
    ///Append one entry to the `implemented-requirements` collection.
    pub fn implemented_requirements(mut self, v: impl Into<ImplementedRequirement>) -> Self {
        self.implemented_requirements.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ControlImplementation`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ControlImplementation, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let source = self.source.ok_or(BuildError::MissingField("source"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(ControlImplementation {
            uuid,
            source,
            description,
            props: self.props,
            links: self.links,
            set_parameters: self.set_parameters,
            implemented_requirements: self.implemented_requirements,
        })
    }
}
impl ControlImplementation {
    /// Return a new builder for this type.
    pub fn builder() -> ControlImplementationBuilder {
        ControlImplementationBuilder::new()
    }
}
///Describes how the containing component or capability implements an individual control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ImplementedRequirement {
    ///Provides a globally unique means to identify a given control implementation by a component.
    pub uuid: uuid::Uuid,
    ///
    pub control_id: String,
    ///A suggestion from the supplier (e.g., component vendor or author) for how the specified control may be implemented if the containing component or capability is instantiated in a system security plan.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub set_parameters: Vec<SetParameter>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statements: Vec<Statement>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ImplementedRequirement`].

Construct via [`ImplementedRequirement::builder()`], chain setters, then call [`ImplementedRequirementBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ImplementedRequirementBuilder {
    uuid: Option<uuid::Uuid>,
    control_id: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    set_parameters: Vec<SetParameter>,
    responsible_roles: Vec<ResponsibleRole>,
    statements: Vec<Statement>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ImplementedRequirementBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            control_id: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            set_parameters: Vec::new(),
            responsible_roles: Vec::new(),
            statements: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ImplementedRequirementBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ImplementedRequirementBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `control-id` field.
    pub fn control_id(mut self, v: impl Into<String>) -> Self {
        self.control_id = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `set-parameters` collection.
    pub fn set_parameters(mut self, v: impl Into<SetParameter>) -> Self {
        self.set_parameters.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Append one entry to the `statements` collection.
    pub fn statements(mut self, v: impl Into<Statement>) -> Self {
        self.statements.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ImplementedRequirement`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ImplementedRequirement, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let control_id = self
            .control_id
            .ok_or(BuildError::MissingField("control-id"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(ImplementedRequirement {
            uuid,
            control_id,
            description,
            props: self.props,
            links: self.links,
            set_parameters: self.set_parameters,
            responsible_roles: self.responsible_roles,
            statements: self.statements,
            remarks: self.remarks,
        })
    }
}
impl ImplementedRequirement {
    /// Return a new builder for this type.
    pub fn builder() -> ImplementedRequirementBuilder {
        ImplementedRequirementBuilder::new()
    }
}
///Identifies which statements within a control are addressed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Statement {
    ///
    pub statement_id: String,
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this control statement elsewhere in this or other OSCAL instances. The UUID of the control statement in the source OSCAL instance is sufficient to reference the data item locally or globally (e.g., in an imported OSCAL instance).
    pub uuid: uuid::Uuid,
    ///A summary of how the containing control statement is implemented by the component or capability.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Statement`].

Construct via [`Statement::builder()`], chain setters, then call [`StatementBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct StatementBuilder {
    statement_id: Option<String>,
    uuid: Option<uuid::Uuid>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_roles: Vec<ResponsibleRole>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl StatementBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            statement_id: None,
            uuid: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_roles: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for StatementBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl StatementBuilder {
    ///Set the `statement-id` field.
    pub fn statement_id(mut self, v: impl Into<String>) -> Self {
        self.statement_id = Some(v.into());
        self
    }
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Statement`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Statement, BuildError> {
        let statement_id = self
            .statement_id
            .ok_or(BuildError::MissingField("statement-id"))?;
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(Statement {
            statement_id,
            uuid,
            description,
            props: self.props,
            links: self.links,
            responsible_roles: self.responsible_roles,
            remarks: self.remarks,
        })
    }
}
impl Statement {
    /// Return a new builder for this type.
    pub fn builder() -> StatementBuilder {
        StatementBuilder::new()
    }
}
///A system security plan, such as those described in NIST SP 800-18.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SystemSecurityPlan {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this system security plan (SSP) elsewhere in this or other OSCAL instances. The locally defined UUID of the SSP can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance).This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    pub metadata: Metadata,
    ///
    pub import_profile: ImportProfile,
    ///
    pub system_characteristics: SystemCharacteristics,
    ///
    pub system_implementation: SystemImplementation,
    ///
    pub control_implementation: SspControlImplementation,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_matter: Option<BackMatter>,
}
/**Builder for [`SystemSecurityPlan`].

Construct via [`SystemSecurityPlan::builder()`], chain setters, then call [`SystemSecurityPlanBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SystemSecurityPlanBuilder {
    uuid: Option<uuid::Uuid>,
    metadata: Option<Metadata>,
    import_profile: Option<ImportProfile>,
    system_characteristics: Option<SystemCharacteristics>,
    system_implementation: Option<SystemImplementation>,
    control_implementation: Option<SspControlImplementation>,
    back_matter: Option<BackMatter>,
}
impl SystemSecurityPlanBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            metadata: None,
            import_profile: None,
            system_characteristics: None,
            system_implementation: None,
            control_implementation: None,
            back_matter: None,
        }
    }
}
impl Default for SystemSecurityPlanBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SystemSecurityPlanBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `metadata` field.
    pub fn metadata(mut self, v: impl Into<Metadata>) -> Self {
        self.metadata = Some(v.into());
        self
    }
    ///Set the `import-profile` field.
    pub fn import_profile(mut self, v: impl Into<ImportProfile>) -> Self {
        self.import_profile = Some(v.into());
        self
    }
    ///Set the `system-characteristics` field.
    pub fn system_characteristics(mut self, v: impl Into<SystemCharacteristics>) -> Self {
        self.system_characteristics = Some(v.into());
        self
    }
    ///Set the `system-implementation` field.
    pub fn system_implementation(mut self, v: impl Into<SystemImplementation>) -> Self {
        self.system_implementation = Some(v.into());
        self
    }
    ///Set the `control-implementation` field.
    pub fn control_implementation(mut self, v: impl Into<SspControlImplementation>) -> Self {
        self.control_implementation = Some(v.into());
        self
    }
    ///Set the `back-matter` field.
    pub fn back_matter(mut self, v: impl Into<BackMatter>) -> Self {
        self.back_matter = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SystemSecurityPlan`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SystemSecurityPlan, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let metadata = self.metadata.ok_or(BuildError::MissingField("metadata"))?;
        let import_profile = self
            .import_profile
            .ok_or(BuildError::MissingField("import-profile"))?;
        let system_characteristics = self
            .system_characteristics
            .ok_or(BuildError::MissingField("system-characteristics"))?;
        let system_implementation = self
            .system_implementation
            .ok_or(BuildError::MissingField("system-implementation"))?;
        let control_implementation = self
            .control_implementation
            .ok_or(BuildError::MissingField("control-implementation"))?;
        Ok(SystemSecurityPlan {
            uuid,
            metadata,
            import_profile,
            system_characteristics,
            system_implementation,
            control_implementation,
            back_matter: self.back_matter,
        })
    }
}
impl SystemSecurityPlan {
    /// Return a new builder for this type.
    pub fn builder() -> SystemSecurityPlanBuilder {
        SystemSecurityPlanBuilder::new()
    }
}
///Used to import the OSCAL profile representing the system's control baseline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ImportProfile {
    ///A resolvable URL reference to the profile or catalog to use as the system's control baseline.
    pub href: crate::primitives::UriReference,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ImportProfile`].

Construct via [`ImportProfile::builder()`], chain setters, then call [`ImportProfileBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ImportProfileBuilder {
    href: Option<crate::primitives::UriReference>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ImportProfileBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            href: None,
            remarks: None,
        }
    }
}
impl Default for ImportProfileBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ImportProfileBuilder {
    ///Set the `href` field.
    pub fn href(mut self, v: impl Into<crate::primitives::UriReference>) -> Self {
        self.href = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ImportProfile`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ImportProfile, BuildError> {
        let href = self.href.ok_or(BuildError::MissingField("href"))?;
        Ok(ImportProfile {
            href,
            remarks: self.remarks,
        })
    }
}
impl ImportProfile {
    /// Return a new builder for this type.
    pub fn builder() -> ImportProfileBuilder {
        ImportProfileBuilder::new()
    }
}
///Contains the characteristics of the system, such as its name, purpose, and security impact level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SystemCharacteristics {
    ///
    #[serde(default)]
    pub system_ids: Vec<SystemId>,
    ///The full name of the system.
    pub system_name: String,
    ///A short name for the system, such as an acronym, that is suitable for display in a data table or summary list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_name_short: Option<String>,
    ///A summary of the system.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_authorized: Option<chrono::NaiveDate>,
    ///The overall information system sensitivity categorization, such as defined by FIPS-199.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_sensitivity_level: Option<String>,
    ///
    pub system_information: SystemInformation,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_impact_level: Option<SecurityImpactLevel>,
    ///
    pub status: Status,
    ///
    pub authorization_boundary: AuthorizationBoundary,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_architecture: Option<NetworkArchitecture>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_flow: Option<DataFlow>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_parties: Vec<ResponsibleParty>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SystemCharacteristics`].

Construct via [`SystemCharacteristics::builder()`], chain setters, then call [`SystemCharacteristicsBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SystemCharacteristicsBuilder {
    system_ids: Vec<SystemId>,
    system_name: Option<String>,
    system_name_short: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    date_authorized: Option<chrono::NaiveDate>,
    security_sensitivity_level: Option<String>,
    system_information: Option<SystemInformation>,
    security_impact_level: Option<SecurityImpactLevel>,
    status: Option<Status>,
    authorization_boundary: Option<AuthorizationBoundary>,
    network_architecture: Option<NetworkArchitecture>,
    data_flow: Option<DataFlow>,
    responsible_parties: Vec<ResponsibleParty>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SystemCharacteristicsBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            system_ids: Vec::new(),
            system_name: None,
            system_name_short: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            date_authorized: None,
            security_sensitivity_level: None,
            system_information: None,
            security_impact_level: None,
            status: None,
            authorization_boundary: None,
            network_architecture: None,
            data_flow: None,
            responsible_parties: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for SystemCharacteristicsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SystemCharacteristicsBuilder {
    ///Append one entry to the `system-ids` collection.
    pub fn system_ids(mut self, v: impl Into<SystemId>) -> Self {
        self.system_ids.push(v.into());
        self
    }
    ///Set the `system-name` field.
    pub fn system_name(mut self, v: impl Into<String>) -> Self {
        self.system_name = Some(v.into());
        self
    }
    ///Set the `system-name-short` field.
    pub fn system_name_short(mut self, v: impl Into<String>) -> Self {
        self.system_name_short = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `date-authorized` field.
    pub fn date_authorized(mut self, v: impl Into<chrono::NaiveDate>) -> Self {
        self.date_authorized = Some(v.into());
        self
    }
    ///Set the `security-sensitivity-level` field.
    pub fn security_sensitivity_level(mut self, v: impl Into<String>) -> Self {
        self.security_sensitivity_level = Some(v.into());
        self
    }
    ///Set the `system-information` field.
    pub fn system_information(mut self, v: impl Into<SystemInformation>) -> Self {
        self.system_information = Some(v.into());
        self
    }
    ///Set the `security-impact-level` field.
    pub fn security_impact_level(mut self, v: impl Into<SecurityImpactLevel>) -> Self {
        self.security_impact_level = Some(v.into());
        self
    }
    ///Set the `status` field.
    pub fn status(mut self, v: impl Into<Status>) -> Self {
        self.status = Some(v.into());
        self
    }
    ///Set the `authorization-boundary` field.
    pub fn authorization_boundary(mut self, v: impl Into<AuthorizationBoundary>) -> Self {
        self.authorization_boundary = Some(v.into());
        self
    }
    ///Set the `network-architecture` field.
    pub fn network_architecture(mut self, v: impl Into<NetworkArchitecture>) -> Self {
        self.network_architecture = Some(v.into());
        self
    }
    ///Set the `data-flow` field.
    pub fn data_flow(mut self, v: impl Into<DataFlow>) -> Self {
        self.data_flow = Some(v.into());
        self
    }
    ///Append one entry to the `responsible-parties` collection.
    pub fn responsible_parties(mut self, v: impl Into<ResponsibleParty>) -> Self {
        self.responsible_parties.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SystemCharacteristics`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SystemCharacteristics, BuildError> {
        let system_name = self
            .system_name
            .ok_or(BuildError::MissingField("system-name"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        let system_information = self
            .system_information
            .ok_or(BuildError::MissingField("system-information"))?;
        let status = self.status.ok_or(BuildError::MissingField("status"))?;
        let authorization_boundary = self
            .authorization_boundary
            .ok_or(BuildError::MissingField("authorization-boundary"))?;
        Ok(SystemCharacteristics {
            system_ids: self.system_ids,
            system_name,
            system_name_short: self.system_name_short,
            description,
            props: self.props,
            links: self.links,
            date_authorized: self.date_authorized,
            security_sensitivity_level: self.security_sensitivity_level,
            system_information,
            security_impact_level: self.security_impact_level,
            status,
            authorization_boundary,
            network_architecture: self.network_architecture,
            data_flow: self.data_flow,
            responsible_parties: self.responsible_parties,
            remarks: self.remarks,
        })
    }
}
impl SystemCharacteristics {
    /// Return a new builder for this type.
    pub fn builder() -> SystemCharacteristicsBuilder {
        SystemCharacteristicsBuilder::new()
    }
}
///A set of information type identifiers qualified by the given identification system used, such as NIST SP 800-60.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Categorization {
    ///Specifies the information type identification system used.
    pub system: url::Url,
    ///A human-oriented, globally unique identifier qualified by the given identification system used, such as NIST SP 800-60. This identifier has cross-instance scope and can be used to reference this system elsewhere in this or other OSCAL instances. This id should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub information_type_ids: Vec<String>,
}
/**Builder for [`Categorization`].

Construct via [`Categorization::builder()`], chain setters, then call [`CategorizationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct CategorizationBuilder {
    system: Option<url::Url>,
    information_type_ids: Vec<String>,
}
impl CategorizationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            system: None,
            information_type_ids: Vec::new(),
        }
    }
}
impl Default for CategorizationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl CategorizationBuilder {
    ///Set the `system` field.
    pub fn system(mut self, v: impl Into<url::Url>) -> Self {
        self.system = Some(v.into());
        self
    }
    ///Append one entry to the `information-type-ids` collection.
    pub fn information_type_ids(mut self, v: impl Into<String>) -> Self {
        self.information_type_ids.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Categorization`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Categorization, BuildError> {
        let system = self.system.ok_or(BuildError::MissingField("system"))?;
        Ok(Categorization {
            system,
            information_type_ids: self.information_type_ids,
        })
    }
}
impl Categorization {
    /// Return a new builder for this type.
    pub fn builder() -> CategorizationBuilder {
        CategorizationBuilder::new()
    }
}
///Contains details about one information type that is stored, processed, or transmitted by the system, such as privacy information, and those defined in NIST SP 800-60.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct InformationType {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this information type elsewhere in this or other OSCAL instances. The locally defined UUID of the information type can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<uuid::Uuid>,
    ///A human readable name for the information type. This title should be meaningful within the context of the system.
    pub title: crate::primitives::MarkupLine,
    ///A summary of how this information type is used within the system.
    pub description: crate::primitives::MarkupMultiline,
    ///A set of information type identifiers qualified by the given identification system used, such as NIST SP 800-60.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categorizations: Vec<Categorization>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidentiality_impact: Option<Impact>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrity_impact: Option<Impact>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability_impact: Option<Impact>,
}
/**Builder for [`InformationType`].

Construct via [`InformationType::builder()`], chain setters, then call [`InformationTypeBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct InformationTypeBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    categorizations: Vec<Categorization>,
    props: Vec<Property>,
    links: Vec<Link>,
    confidentiality_impact: Option<Impact>,
    integrity_impact: Option<Impact>,
    availability_impact: Option<Impact>,
}
impl InformationTypeBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            categorizations: Vec::new(),
            props: Vec::new(),
            links: Vec::new(),
            confidentiality_impact: None,
            integrity_impact: None,
            availability_impact: None,
        }
    }
}
impl Default for InformationTypeBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl InformationTypeBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `categorizations` collection.
    pub fn categorizations(mut self, v: impl Into<Categorization>) -> Self {
        self.categorizations.push(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `confidentiality-impact` field.
    pub fn confidentiality_impact(mut self, v: impl Into<Impact>) -> Self {
        self.confidentiality_impact = Some(v.into());
        self
    }
    ///Set the `integrity-impact` field.
    pub fn integrity_impact(mut self, v: impl Into<Impact>) -> Self {
        self.integrity_impact = Some(v.into());
        self
    }
    ///Set the `availability-impact` field.
    pub fn availability_impact(mut self, v: impl Into<Impact>) -> Self {
        self.availability_impact = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`InformationType`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<InformationType, BuildError> {
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(InformationType {
            uuid: self.uuid,
            title,
            description,
            categorizations: self.categorizations,
            props: self.props,
            links: self.links,
            confidentiality_impact: self.confidentiality_impact,
            integrity_impact: self.integrity_impact,
            availability_impact: self.availability_impact,
        })
    }
}
impl InformationType {
    /// Return a new builder for this type.
    pub fn builder() -> InformationTypeBuilder {
        InformationTypeBuilder::new()
    }
}
///Contains details about all information types that are stored, processed, or transmitted by the system, such as privacy information, and those defined in NIST SP 800-60.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SystemInformation {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///Contains details about one information type that is stored, processed, or transmitted by the system, such as privacy information, and those defined in NIST SP 800-60.
    #[serde(default)]
    pub information_types: Vec<InformationType>,
}
/**Builder for [`SystemInformation`].

Construct via [`SystemInformation::builder()`], chain setters, then call [`SystemInformationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SystemInformationBuilder {
    props: Vec<Property>,
    links: Vec<Link>,
    information_types: Vec<InformationType>,
}
impl SystemInformationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            props: Vec::new(),
            links: Vec::new(),
            information_types: Vec::new(),
        }
    }
}
impl Default for SystemInformationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SystemInformationBuilder {
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `information-types` collection.
    pub fn information_types(mut self, v: impl Into<InformationType>) -> Self {
        self.information_types.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SystemInformation`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SystemInformation, BuildError> {
        Ok(SystemInformation {
            props: self.props,
            links: self.links,
            information_types: self.information_types,
        })
    }
}
impl SystemInformation {
    /// Return a new builder for this type.
    pub fn builder() -> SystemInformationBuilder {
        SystemInformationBuilder::new()
    }
}
///The expected level of impact resulting from the described information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Impact {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    pub base: String,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<String>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adjustment_justification: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Impact`].

Construct via [`Impact::builder()`], chain setters, then call [`ImpactBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ImpactBuilder {
    props: Vec<Property>,
    links: Vec<Link>,
    base: Option<String>,
    selected: Option<String>,
    adjustment_justification: Option<crate::primitives::MarkupMultiline>,
}
impl ImpactBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            props: Vec::new(),
            links: Vec::new(),
            base: None,
            selected: None,
            adjustment_justification: None,
        }
    }
}
impl Default for ImpactBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ImpactBuilder {
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `base` field.
    pub fn base(mut self, v: impl Into<String>) -> Self {
        self.base = Some(v.into());
        self
    }
    ///Set the `selected` field.
    pub fn selected(mut self, v: impl Into<String>) -> Self {
        self.selected = Some(v.into());
        self
    }
    ///Set the `adjustment-justification` field.
    pub fn adjustment_justification(
        mut self,
        v: impl Into<crate::primitives::MarkupMultiline>,
    ) -> Self {
        self.adjustment_justification = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Impact`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Impact, BuildError> {
        let base = self.base.ok_or(BuildError::MissingField("base"))?;
        Ok(Impact {
            props: self.props,
            links: self.links,
            base,
            selected: self.selected,
            adjustment_justification: self.adjustment_justification,
        })
    }
}
impl Impact {
    /// Return a new builder for this type.
    pub fn builder() -> ImpactBuilder {
        ImpactBuilder::new()
    }
}
///The overall level of expected impact resulting from unauthorized disclosure, modification, or loss of access to information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SecurityImpactLevel {
    ///A target-level of confidentiality for the system, based on the sensitivity of information within the system.
    pub security_objective_confidentiality: String,
    ///A target-level of integrity for the system, based on the sensitivity of information within the system.
    pub security_objective_integrity: String,
    ///A target-level of availability for the system, based on the sensitivity of information within the system.
    pub security_objective_availability: String,
}
/**Builder for [`SecurityImpactLevel`].

Construct via [`SecurityImpactLevel::builder()`], chain setters, then call [`SecurityImpactLevelBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SecurityImpactLevelBuilder {
    security_objective_confidentiality: Option<String>,
    security_objective_integrity: Option<String>,
    security_objective_availability: Option<String>,
}
impl SecurityImpactLevelBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            security_objective_confidentiality: None,
            security_objective_integrity: None,
            security_objective_availability: None,
        }
    }
}
impl Default for SecurityImpactLevelBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SecurityImpactLevelBuilder {
    ///Set the `security-objective-confidentiality` field.
    pub fn security_objective_confidentiality(mut self, v: impl Into<String>) -> Self {
        self.security_objective_confidentiality = Some(v.into());
        self
    }
    ///Set the `security-objective-integrity` field.
    pub fn security_objective_integrity(mut self, v: impl Into<String>) -> Self {
        self.security_objective_integrity = Some(v.into());
        self
    }
    ///Set the `security-objective-availability` field.
    pub fn security_objective_availability(mut self, v: impl Into<String>) -> Self {
        self.security_objective_availability = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SecurityImpactLevel`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SecurityImpactLevel, BuildError> {
        let security_objective_confidentiality =
            self.security_objective_confidentiality
                .ok_or(BuildError::MissingField(
                    "security-objective-confidentiality",
                ))?;
        let security_objective_integrity = self
            .security_objective_integrity
            .ok_or(BuildError::MissingField("security-objective-integrity"))?;
        let security_objective_availability = self
            .security_objective_availability
            .ok_or(BuildError::MissingField("security-objective-availability"))?;
        Ok(SecurityImpactLevel {
            security_objective_confidentiality,
            security_objective_integrity,
            security_objective_availability,
        })
    }
}
impl SecurityImpactLevel {
    /// Return a new builder for this type.
    pub fn builder() -> SecurityImpactLevelBuilder {
        SecurityImpactLevelBuilder::new()
    }
}
///Describes the operational status of the system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Status {
    ///The current operating status.
    pub state: String,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Status`].

Construct via [`Status::builder()`], chain setters, then call [`StatusBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct StatusBuilder {
    state: Option<String>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl StatusBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            state: None,
            remarks: None,
        }
    }
}
impl Default for StatusBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl StatusBuilder {
    ///Set the `state` field.
    pub fn state(mut self, v: impl Into<String>) -> Self {
        self.state = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Status`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Status, BuildError> {
        let state = self.state.ok_or(BuildError::MissingField("state"))?;
        Ok(Status {
            state,
            remarks: self.remarks,
        })
    }
}
impl Status {
    /// Return a new builder for this type.
    pub fn builder() -> StatusBuilder {
        StatusBuilder::new()
    }
}
///A description of this system's authorization boundary, optionally supplemented by diagrams that illustrate the authorization boundary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AuthorizationBoundary {
    ///A summary of the system's authorization boundary.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagrams: Vec<Diagram>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`AuthorizationBoundary`].

Construct via [`AuthorizationBoundary::builder()`], chain setters, then call [`AuthorizationBoundaryBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct AuthorizationBoundaryBuilder {
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    diagrams: Vec<Diagram>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl AuthorizationBoundaryBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            diagrams: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for AuthorizationBoundaryBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl AuthorizationBoundaryBuilder {
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `diagrams` collection.
    pub fn diagrams(mut self, v: impl Into<Diagram>) -> Self {
        self.diagrams.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`AuthorizationBoundary`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<AuthorizationBoundary, BuildError> {
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(AuthorizationBoundary {
            description,
            props: self.props,
            links: self.links,
            diagrams: self.diagrams,
            remarks: self.remarks,
        })
    }
}
impl AuthorizationBoundary {
    /// Return a new builder for this type.
    pub fn builder() -> AuthorizationBoundaryBuilder {
        AuthorizationBoundaryBuilder::new()
    }
}
///A graphic that provides a visual representation the system, or some aspect of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Diagram {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this diagram elsewhere in this or other OSCAL instances. The locally defined UUID of the diagram can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///A summary of the diagram.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///A brief caption to annotate the diagram.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::primitives::MarkupLine>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Diagram`].

Construct via [`Diagram::builder()`], chain setters, then call [`DiagramBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct DiagramBuilder {
    uuid: Option<uuid::Uuid>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    caption: Option<crate::primitives::MarkupLine>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl DiagramBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            caption: None,
            remarks: None,
        }
    }
}
impl Default for DiagramBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl DiagramBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `caption` field.
    pub fn caption(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.caption = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Diagram`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Diagram, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        Ok(Diagram {
            uuid,
            description: self.description,
            props: self.props,
            links: self.links,
            caption: self.caption,
            remarks: self.remarks,
        })
    }
}
impl Diagram {
    /// Return a new builder for this type.
    pub fn builder() -> DiagramBuilder {
        DiagramBuilder::new()
    }
}
///A description of the system's network architecture, optionally supplemented by diagrams that illustrate the network architecture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct NetworkArchitecture {
    ///A summary of the system's network architecture.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagrams: Vec<Diagram>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`NetworkArchitecture`].

Construct via [`NetworkArchitecture::builder()`], chain setters, then call [`NetworkArchitectureBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct NetworkArchitectureBuilder {
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    diagrams: Vec<Diagram>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl NetworkArchitectureBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            diagrams: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for NetworkArchitectureBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl NetworkArchitectureBuilder {
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `diagrams` collection.
    pub fn diagrams(mut self, v: impl Into<Diagram>) -> Self {
        self.diagrams.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`NetworkArchitecture`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<NetworkArchitecture, BuildError> {
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(NetworkArchitecture {
            description,
            props: self.props,
            links: self.links,
            diagrams: self.diagrams,
            remarks: self.remarks,
        })
    }
}
impl NetworkArchitecture {
    /// Return a new builder for this type.
    pub fn builder() -> NetworkArchitectureBuilder {
        NetworkArchitectureBuilder::new()
    }
}
///A description of the logical flow of information within the system and across its boundaries, optionally supplemented by diagrams that illustrate these flows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DataFlow {
    ///A summary of the system's data flow.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagrams: Vec<Diagram>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`DataFlow`].

Construct via [`DataFlow::builder()`], chain setters, then call [`DataFlowBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct DataFlowBuilder {
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    diagrams: Vec<Diagram>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl DataFlowBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            diagrams: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for DataFlowBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl DataFlowBuilder {
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `diagrams` collection.
    pub fn diagrams(mut self, v: impl Into<Diagram>) -> Self {
        self.diagrams.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`DataFlow`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<DataFlow, BuildError> {
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(DataFlow {
            description,
            props: self.props,
            links: self.links,
            diagrams: self.diagrams,
            remarks: self.remarks,
        })
    }
}
impl DataFlow {
    /// Return a new builder for this type.
    pub fn builder() -> DataFlowBuilder {
        DataFlowBuilder::new()
    }
}
///A description of another authorized system from which this system inherits capabilities that satisfy security requirements. Another term for this concept is a common control provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct LeveragedAuthorization {
    ///A machine-oriented, globally unique identifier with cross-instance scope and can be used to reference this leveraged authorization elsewhere in this or other OSCAL instances. The locally defined UUID of the leveraged authorization can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///A human readable name for the leveraged authorization in the context of the system.
    pub title: crate::primitives::MarkupLine,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///A machine-oriented identifier reference to the party that manages the leveraged system.
    pub party_uuid: uuid::Uuid,
    ///
    pub date_authorized: chrono::NaiveDate,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`LeveragedAuthorization`].

Construct via [`LeveragedAuthorization::builder()`], chain setters, then call [`LeveragedAuthorizationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct LeveragedAuthorizationBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    props: Vec<Property>,
    links: Vec<Link>,
    party_uuid: Option<uuid::Uuid>,
    date_authorized: Option<chrono::NaiveDate>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl LeveragedAuthorizationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            props: Vec::new(),
            links: Vec::new(),
            party_uuid: None,
            date_authorized: None,
            remarks: None,
        }
    }
}
impl Default for LeveragedAuthorizationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl LeveragedAuthorizationBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Set the `party-uuid` field.
    pub fn party_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.party_uuid = Some(v.into());
        self
    }
    ///Set the `date-authorized` field.
    pub fn date_authorized(mut self, v: impl Into<chrono::NaiveDate>) -> Self {
        self.date_authorized = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`LeveragedAuthorization`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<LeveragedAuthorization, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        let party_uuid = self
            .party_uuid
            .ok_or(BuildError::MissingField("party-uuid"))?;
        let date_authorized = self
            .date_authorized
            .ok_or(BuildError::MissingField("date-authorized"))?;
        Ok(LeveragedAuthorization {
            uuid,
            title,
            props: self.props,
            links: self.links,
            party_uuid,
            date_authorized,
            remarks: self.remarks,
        })
    }
}
impl LeveragedAuthorization {
    /// Return a new builder for this type.
    pub fn builder() -> LeveragedAuthorizationBuilder {
        LeveragedAuthorizationBuilder::new()
    }
}
///Provides information as to how the system is implemented.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SystemImplementation {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///A description of another authorized system from which this system inherits capabilities that satisfy security requirements. Another term for this concept is a common control provider.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leveraged_authorizations: Vec<LeveragedAuthorization>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub users: Vec<SystemUser>,
    ///
    #[serde(default)]
    pub components: Vec<SystemComponent>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inventory_items: Vec<InventoryItem>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SystemImplementation`].

Construct via [`SystemImplementation::builder()`], chain setters, then call [`SystemImplementationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SystemImplementationBuilder {
    props: Vec<Property>,
    links: Vec<Link>,
    leveraged_authorizations: Vec<LeveragedAuthorization>,
    users: Vec<SystemUser>,
    components: Vec<SystemComponent>,
    inventory_items: Vec<InventoryItem>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SystemImplementationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            props: Vec::new(),
            links: Vec::new(),
            leveraged_authorizations: Vec::new(),
            users: Vec::new(),
            components: Vec::new(),
            inventory_items: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for SystemImplementationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SystemImplementationBuilder {
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `leveraged-authorizations` collection.
    pub fn leveraged_authorizations(mut self, v: impl Into<LeveragedAuthorization>) -> Self {
        self.leveraged_authorizations.push(v.into());
        self
    }
    ///Append one entry to the `users` collection.
    pub fn users(mut self, v: impl Into<SystemUser>) -> Self {
        self.users.push(v.into());
        self
    }
    ///Append one entry to the `components` collection.
    pub fn components(mut self, v: impl Into<SystemComponent>) -> Self {
        self.components.push(v.into());
        self
    }
    ///Append one entry to the `inventory-items` collection.
    pub fn inventory_items(mut self, v: impl Into<InventoryItem>) -> Self {
        self.inventory_items.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SystemImplementation`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SystemImplementation, BuildError> {
        Ok(SystemImplementation {
            props: self.props,
            links: self.links,
            leveraged_authorizations: self.leveraged_authorizations,
            users: self.users,
            components: self.components,
            inventory_items: self.inventory_items,
            remarks: self.remarks,
        })
    }
}
impl SystemImplementation {
    /// Return a new builder for this type.
    pub fn builder() -> SystemImplementationBuilder {
        SystemImplementationBuilder::new()
    }
}
///Describes how the system satisfies a set of controls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SspControlImplementation {
    ///A statement describing important things to know about how this set of control satisfaction documentation is approached.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub set_parameters: Vec<SetParameter>,
    ///
    #[serde(default)]
    pub implemented_requirements: Vec<SspImplementedRequirement>,
}
/**Builder for [`SspControlImplementation`].

Construct via [`SspControlImplementation::builder()`], chain setters, then call [`SspControlImplementationBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SspControlImplementationBuilder {
    description: Option<crate::primitives::MarkupMultiline>,
    set_parameters: Vec<SetParameter>,
    implemented_requirements: Vec<SspImplementedRequirement>,
}
impl SspControlImplementationBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            description: None,
            set_parameters: Vec::new(),
            implemented_requirements: Vec::new(),
        }
    }
}
impl Default for SspControlImplementationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SspControlImplementationBuilder {
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `set-parameters` collection.
    pub fn set_parameters(mut self, v: impl Into<SetParameter>) -> Self {
        self.set_parameters.push(v.into());
        self
    }
    ///Append one entry to the `implemented-requirements` collection.
    pub fn implemented_requirements(mut self, v: impl Into<SspImplementedRequirement>) -> Self {
        self.implemented_requirements.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SspControlImplementation`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SspControlImplementation, BuildError> {
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(SspControlImplementation {
            description,
            set_parameters: self.set_parameters,
            implemented_requirements: self.implemented_requirements,
        })
    }
}
impl SspControlImplementation {
    /// Return a new builder for this type.
    pub fn builder() -> SspControlImplementationBuilder {
        SspControlImplementationBuilder::new()
    }
}
///Describes how the system satisfies the requirements of an individual control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SspImplementedRequirement {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this control requirement elsewhere in this or other OSCAL instances. The locally defined UUID of the control requirement can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    pub control_id: String,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub set_parameters: Vec<SetParameter>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statements: Vec<SspStatement>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_components: Vec<ByComponent>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SspImplementedRequirement`].

Construct via [`SspImplementedRequirement::builder()`], chain setters, then call [`SspImplementedRequirementBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SspImplementedRequirementBuilder {
    uuid: Option<uuid::Uuid>,
    control_id: Option<String>,
    props: Vec<Property>,
    links: Vec<Link>,
    set_parameters: Vec<SetParameter>,
    responsible_roles: Vec<ResponsibleRole>,
    statements: Vec<SspStatement>,
    by_components: Vec<ByComponent>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SspImplementedRequirementBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            control_id: None,
            props: Vec::new(),
            links: Vec::new(),
            set_parameters: Vec::new(),
            responsible_roles: Vec::new(),
            statements: Vec::new(),
            by_components: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for SspImplementedRequirementBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SspImplementedRequirementBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `control-id` field.
    pub fn control_id(mut self, v: impl Into<String>) -> Self {
        self.control_id = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `set-parameters` collection.
    pub fn set_parameters(mut self, v: impl Into<SetParameter>) -> Self {
        self.set_parameters.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Append one entry to the `statements` collection.
    pub fn statements(mut self, v: impl Into<SspStatement>) -> Self {
        self.statements.push(v.into());
        self
    }
    ///Append one entry to the `by-components` collection.
    pub fn by_components(mut self, v: impl Into<ByComponent>) -> Self {
        self.by_components.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SspImplementedRequirement`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SspImplementedRequirement, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let control_id = self
            .control_id
            .ok_or(BuildError::MissingField("control-id"))?;
        Ok(SspImplementedRequirement {
            uuid,
            control_id,
            props: self.props,
            links: self.links,
            set_parameters: self.set_parameters,
            responsible_roles: self.responsible_roles,
            statements: self.statements,
            by_components: self.by_components,
            remarks: self.remarks,
        })
    }
}
impl SspImplementedRequirement {
    /// Return a new builder for this type.
    pub fn builder() -> SspImplementedRequirementBuilder {
        SspImplementedRequirementBuilder::new()
    }
}
///Identifies which statements within a control are addressed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SspStatement {
    ///
    pub statement_id: String,
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this control statement elsewhere in this or other OSCAL instances. The UUID of the control statement in the source OSCAL instance is sufficient to reference the data item locally or globally (e.g., in an imported OSCAL instance).
    pub uuid: uuid::Uuid,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_components: Vec<ByComponent>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`SspStatement`].

Construct via [`SspStatement::builder()`], chain setters, then call [`SspStatementBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SspStatementBuilder {
    statement_id: Option<String>,
    uuid: Option<uuid::Uuid>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_roles: Vec<ResponsibleRole>,
    by_components: Vec<ByComponent>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SspStatementBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            statement_id: None,
            uuid: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_roles: Vec::new(),
            by_components: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for SspStatementBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SspStatementBuilder {
    ///Set the `statement-id` field.
    pub fn statement_id(mut self, v: impl Into<String>) -> Self {
        self.statement_id = Some(v.into());
        self
    }
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Append one entry to the `by-components` collection.
    pub fn by_components(mut self, v: impl Into<ByComponent>) -> Self {
        self.by_components.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`SspStatement`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<SspStatement, BuildError> {
        let statement_id = self
            .statement_id
            .ok_or(BuildError::MissingField("statement-id"))?;
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        Ok(SspStatement {
            statement_id,
            uuid,
            props: self.props,
            links: self.links,
            responsible_roles: self.responsible_roles,
            by_components: self.by_components,
            remarks: self.remarks,
        })
    }
}
impl SspStatement {
    /// Return a new builder for this type.
    pub fn builder() -> SspStatementBuilder {
        SspStatementBuilder::new()
    }
}
///Describes a capability which may be inherited by a leveraging system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Provided {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this provided entry elsewhere in this or other OSCAL instances. The locally defined UUID of the provided entry can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///An implementation statement that describes the aspects of the control or control statement implementation that can be provided to another system leveraging this system.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Provided`].

Construct via [`Provided::builder()`], chain setters, then call [`ProvidedBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ProvidedBuilder {
    uuid: Option<uuid::Uuid>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_roles: Vec<ResponsibleRole>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ProvidedBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_roles: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ProvidedBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ProvidedBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Provided`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Provided, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(Provided {
            uuid,
            description,
            props: self.props,
            links: self.links,
            responsible_roles: self.responsible_roles,
            remarks: self.remarks,
        })
    }
}
impl Provided {
    /// Return a new builder for this type.
    pub fn builder() -> ProvidedBuilder {
        ProvidedBuilder::new()
    }
}
///Describes a control implementation responsibility imposed on a leveraging system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Responsibility {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this responsibility elsewhere in this or other OSCAL instances. The locally defined UUID of the responsibility can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provided_uuid: Option<String>,
    ///An implementation statement that describes the aspects of the control or control statement implementation that a leveraging system must implement to satisfy the control provided by a leveraged system.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Responsibility`].

Construct via [`Responsibility::builder()`], chain setters, then call [`ResponsibilityBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ResponsibilityBuilder {
    uuid: Option<uuid::Uuid>,
    provided_uuid: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_roles: Vec<ResponsibleRole>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ResponsibilityBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            provided_uuid: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_roles: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ResponsibilityBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ResponsibilityBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `provided-uuid` field.
    pub fn provided_uuid(mut self, v: impl Into<String>) -> Self {
        self.provided_uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Responsibility`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Responsibility, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(Responsibility {
            uuid,
            provided_uuid: self.provided_uuid,
            description,
            props: self.props,
            links: self.links,
            responsible_roles: self.responsible_roles,
            remarks: self.remarks,
        })
    }
}
impl Responsibility {
    /// Return a new builder for this type.
    pub fn builder() -> ResponsibilityBuilder {
        ResponsibilityBuilder::new()
    }
}
///Identifies content intended for external consumption, such as with leveraged organizations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Export {
    ///An implementation statement that describes the aspects of the control or control statement implementation that can be available to another system leveraging this system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<crate::primitives::MarkupMultiline>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///Describes a capability which may be inherited by a leveraging system.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provided: Vec<Provided>,
    ///Describes a control implementation responsibility imposed on a leveraging system.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsibilities: Vec<Responsibility>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Export`].

Construct via [`Export::builder()`], chain setters, then call [`ExportBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ExportBuilder {
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    provided: Vec<Provided>,
    responsibilities: Vec<Responsibility>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ExportBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            provided: Vec::new(),
            responsibilities: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ExportBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ExportBuilder {
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `provided` collection.
    pub fn provided(mut self, v: impl Into<Provided>) -> Self {
        self.provided.push(v.into());
        self
    }
    ///Append one entry to the `responsibilities` collection.
    pub fn responsibilities(mut self, v: impl Into<Responsibility>) -> Self {
        self.responsibilities.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Export`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Export, BuildError> {
        Ok(Export {
            description: self.description,
            props: self.props,
            links: self.links,
            provided: self.provided,
            responsibilities: self.responsibilities,
            remarks: self.remarks,
        })
    }
}
impl Export {
    /// Return a new builder for this type.
    pub fn builder() -> ExportBuilder {
        ExportBuilder::new()
    }
}
///Describes a control implementation inherited by a leveraging system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Inherited {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this inherited entry elsewhere in this or other OSCAL instances. The locally defined UUID of the inherited control implementation can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provided_uuid: Option<String>,
    ///An implementation statement that describes the aspects of a control or control statement implementation that a leveraging system is inheriting from a leveraged system.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
}
/**Builder for [`Inherited`].

Construct via [`Inherited::builder()`], chain setters, then call [`InheritedBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct InheritedBuilder {
    uuid: Option<uuid::Uuid>,
    provided_uuid: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_roles: Vec<ResponsibleRole>,
}
impl InheritedBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            provided_uuid: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_roles: Vec::new(),
        }
    }
}
impl Default for InheritedBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl InheritedBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `provided-uuid` field.
    pub fn provided_uuid(mut self, v: impl Into<String>) -> Self {
        self.provided_uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Inherited`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Inherited, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(Inherited {
            uuid,
            provided_uuid: self.provided_uuid,
            description,
            props: self.props,
            links: self.links,
            responsible_roles: self.responsible_roles,
        })
    }
}
impl Inherited {
    /// Return a new builder for this type.
    pub fn builder() -> InheritedBuilder {
        InheritedBuilder::new()
    }
}
///Describes how this system satisfies a responsibility imposed by a leveraged system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Satisfied {
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this satisfied control implementation entry elsewhere in this or other OSCAL instances. The locally defined UUID of the control implementation can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub responsibility_uuid: Option<String>,
    ///An implementation statement that describes the aspects of a control or control statement implementation that a leveraging system is implementing based on a requirement from a leveraged system.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`Satisfied`].

Construct via [`Satisfied::builder()`], chain setters, then call [`SatisfiedBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct SatisfiedBuilder {
    uuid: Option<uuid::Uuid>,
    responsibility_uuid: Option<String>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    responsible_roles: Vec<ResponsibleRole>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl SatisfiedBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            responsibility_uuid: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            responsible_roles: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for SatisfiedBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl SatisfiedBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `responsibility-uuid` field.
    pub fn responsibility_uuid(mut self, v: impl Into<String>) -> Self {
        self.responsibility_uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`Satisfied`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<Satisfied, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(Satisfied {
            uuid,
            responsibility_uuid: self.responsibility_uuid,
            description,
            props: self.props,
            links: self.links,
            responsible_roles: self.responsible_roles,
            remarks: self.remarks,
        })
    }
}
impl Satisfied {
    /// Return a new builder for this type.
    pub fn builder() -> SatisfiedBuilder {
        SatisfiedBuilder::new()
    }
}
///Defines how the referenced component implements a set of controls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ByComponent {
    ///A machine-oriented identifier reference to the component that is implementing a given control.
    pub component_uuid: uuid::Uuid,
    ///A machine-oriented, globally unique identifier with cross-instance scope that can be used to reference this by-component entry elsewhere in this or other OSCAL instances. The locally defined UUID of the by-component entry can be used to reference the data item locally or globally (e.g., in an imported OSCAL instance). This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///An implementation statement that describes how a control or a control statement is implemented within the referenced system component.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub set_parameters: Vec<SetParameter>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implementation_status: Option<ImplementationStatus>,
    ///Identifies content intended for external consumption, such as with leveraged organizations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export: Option<Export>,
    ///Describes a control implementation inherited by a leveraging system.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inherited: Vec<Inherited>,
    ///Describes how this system satisfies a responsibility imposed by a leveraged system.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub satisfied: Vec<Satisfied>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responsible_roles: Vec<ResponsibleRole>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`ByComponent`].

Construct via [`ByComponent::builder()`], chain setters, then call [`ByComponentBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct ByComponentBuilder {
    component_uuid: Option<uuid::Uuid>,
    uuid: Option<uuid::Uuid>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    set_parameters: Vec<SetParameter>,
    implementation_status: Option<ImplementationStatus>,
    export: Option<Export>,
    inherited: Vec<Inherited>,
    satisfied: Vec<Satisfied>,
    responsible_roles: Vec<ResponsibleRole>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl ByComponentBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            component_uuid: None,
            uuid: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            set_parameters: Vec::new(),
            implementation_status: None,
            export: None,
            inherited: Vec::new(),
            satisfied: Vec::new(),
            responsible_roles: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for ByComponentBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl ByComponentBuilder {
    ///Set the `component-uuid` field.
    pub fn component_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.component_uuid = Some(v.into());
        self
    }
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `set-parameters` collection.
    pub fn set_parameters(mut self, v: impl Into<SetParameter>) -> Self {
        self.set_parameters.push(v.into());
        self
    }
    ///Set the `implementation-status` field.
    pub fn implementation_status(mut self, v: impl Into<ImplementationStatus>) -> Self {
        self.implementation_status = Some(v.into());
        self
    }
    ///Set the `export` field.
    pub fn export(mut self, v: impl Into<Export>) -> Self {
        self.export = Some(v.into());
        self
    }
    ///Append one entry to the `inherited` collection.
    pub fn inherited(mut self, v: impl Into<Inherited>) -> Self {
        self.inherited.push(v.into());
        self
    }
    ///Append one entry to the `satisfied` collection.
    pub fn satisfied(mut self, v: impl Into<Satisfied>) -> Self {
        self.satisfied.push(v.into());
        self
    }
    ///Append one entry to the `responsible-roles` collection.
    pub fn responsible_roles(mut self, v: impl Into<ResponsibleRole>) -> Self {
        self.responsible_roles.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`ByComponent`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<ByComponent, BuildError> {
        let component_uuid = self
            .component_uuid
            .ok_or(BuildError::MissingField("component-uuid"))?;
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(ByComponent {
            component_uuid,
            uuid,
            description,
            props: self.props,
            links: self.links,
            set_parameters: self.set_parameters,
            implementation_status: self.implementation_status,
            export: self.export,
            inherited: self.inherited,
            satisfied: self.satisfied,
            responsible_roles: self.responsible_roles,
            remarks: self.remarks,
        })
    }
}
impl ByComponent {
    /// Return a new builder for this type.
    pub fn builder() -> ByComponentBuilder {
        ByComponentBuilder::new()
    }
}
///A plan of action and milestones which identifies initial and residual risks, deviations, and disposition, such as those required by FedRAMP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct PlanOfActionAndMilestones {
    ///A machine-oriented, globally unique identifier with instancescope that can be used to reference this POA&M instance in this OSCAL instance. This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    pub uuid: uuid::Uuid,
    ///
    pub metadata: Metadata,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub import_ssp: Option<ImportSsp>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_id: Option<SystemId>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_definitions: Option<LocalDefinitions>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub observations: Vec<Observation>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub risks: Vec<Risk>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub findings: Vec<Finding>,
    ///
    #[serde(default)]
    pub poam_items: Vec<PoamItem>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_matter: Option<BackMatter>,
}
/**Builder for [`PlanOfActionAndMilestones`].

Construct via [`PlanOfActionAndMilestones::builder()`], chain setters, then call [`PlanOfActionAndMilestonesBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct PlanOfActionAndMilestonesBuilder {
    uuid: Option<uuid::Uuid>,
    metadata: Option<Metadata>,
    import_ssp: Option<ImportSsp>,
    system_id: Option<SystemId>,
    local_definitions: Option<LocalDefinitions>,
    observations: Vec<Observation>,
    risks: Vec<Risk>,
    findings: Vec<Finding>,
    poam_items: Vec<PoamItem>,
    back_matter: Option<BackMatter>,
}
impl PlanOfActionAndMilestonesBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            metadata: None,
            import_ssp: None,
            system_id: None,
            local_definitions: None,
            observations: Vec::new(),
            risks: Vec::new(),
            findings: Vec::new(),
            poam_items: Vec::new(),
            back_matter: None,
        }
    }
}
impl Default for PlanOfActionAndMilestonesBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl PlanOfActionAndMilestonesBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `metadata` field.
    pub fn metadata(mut self, v: impl Into<Metadata>) -> Self {
        self.metadata = Some(v.into());
        self
    }
    ///Set the `import-ssp` field.
    pub fn import_ssp(mut self, v: impl Into<ImportSsp>) -> Self {
        self.import_ssp = Some(v.into());
        self
    }
    ///Set the `system-id` field.
    pub fn system_id(mut self, v: impl Into<SystemId>) -> Self {
        self.system_id = Some(v.into());
        self
    }
    ///Set the `local-definitions` field.
    pub fn local_definitions(mut self, v: impl Into<LocalDefinitions>) -> Self {
        self.local_definitions = Some(v.into());
        self
    }
    ///Append one entry to the `observations` collection.
    pub fn observations(mut self, v: impl Into<Observation>) -> Self {
        self.observations.push(v.into());
        self
    }
    ///Append one entry to the `risks` collection.
    pub fn risks(mut self, v: impl Into<Risk>) -> Self {
        self.risks.push(v.into());
        self
    }
    ///Append one entry to the `findings` collection.
    pub fn findings(mut self, v: impl Into<Finding>) -> Self {
        self.findings.push(v.into());
        self
    }
    ///Append one entry to the `poam-items` collection.
    pub fn poam_items(mut self, v: impl Into<PoamItem>) -> Self {
        self.poam_items.push(v.into());
        self
    }
    ///Set the `back-matter` field.
    pub fn back_matter(mut self, v: impl Into<BackMatter>) -> Self {
        self.back_matter = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`PlanOfActionAndMilestones`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<PlanOfActionAndMilestones, BuildError> {
        let uuid = self.uuid.ok_or(BuildError::MissingField("uuid"))?;
        let metadata = self.metadata.ok_or(BuildError::MissingField("metadata"))?;
        Ok(PlanOfActionAndMilestones {
            uuid,
            metadata,
            import_ssp: self.import_ssp,
            system_id: self.system_id,
            local_definitions: self.local_definitions,
            observations: self.observations,
            risks: self.risks,
            findings: self.findings,
            poam_items: self.poam_items,
            back_matter: self.back_matter,
        })
    }
}
impl PlanOfActionAndMilestones {
    /// Return a new builder for this type.
    pub fn builder() -> PlanOfActionAndMilestonesBuilder {
        PlanOfActionAndMilestonesBuilder::new()
    }
}
///Allows components, and inventory-items to be defined within the POA&M for circumstances where no OSCAL-based SSP exists, or is not delivered with the POA&M.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct LocalDefinitions {
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<SystemComponent>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inventory_items: Vec<InventoryItem>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assessment_assets: Option<AssessmentAssets>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`LocalDefinitions`].

Construct via [`LocalDefinitions::builder()`], chain setters, then call [`LocalDefinitionsBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct LocalDefinitionsBuilder {
    components: Vec<SystemComponent>,
    inventory_items: Vec<InventoryItem>,
    assessment_assets: Option<AssessmentAssets>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl LocalDefinitionsBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
            inventory_items: Vec::new(),
            assessment_assets: None,
            remarks: None,
        }
    }
}
impl Default for LocalDefinitionsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl LocalDefinitionsBuilder {
    ///Append one entry to the `components` collection.
    pub fn components(mut self, v: impl Into<SystemComponent>) -> Self {
        self.components.push(v.into());
        self
    }
    ///Append one entry to the `inventory-items` collection.
    pub fn inventory_items(mut self, v: impl Into<InventoryItem>) -> Self {
        self.inventory_items.push(v.into());
        self
    }
    ///Set the `assessment-assets` field.
    pub fn assessment_assets(mut self, v: impl Into<AssessmentAssets>) -> Self {
        self.assessment_assets = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`LocalDefinitions`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<LocalDefinitions, BuildError> {
        Ok(LocalDefinitions {
            components: self.components,
            inventory_items: self.inventory_items,
            assessment_assets: self.assessment_assets,
            remarks: self.remarks,
        })
    }
}
impl LocalDefinitions {
    /// Return a new builder for this type.
    pub fn builder() -> LocalDefinitionsBuilder {
        LocalDefinitionsBuilder::new()
    }
}
///Identifies the source of the finding, such as a tool or person.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct PoamItemOrigin {
    ///
    #[serde(default)]
    pub actors: Vec<OriginActor>,
}
/**Builder for [`PoamItemOrigin`].

Construct via [`PoamItemOrigin::builder()`], chain setters, then call [`PoamItemOriginBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct PoamItemOriginBuilder {
    actors: Vec<OriginActor>,
}
impl PoamItemOriginBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self { actors: Vec::new() }
    }
}
impl Default for PoamItemOriginBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl PoamItemOriginBuilder {
    ///Append one entry to the `actors` collection.
    pub fn actors(mut self, v: impl Into<OriginActor>) -> Self {
        self.actors.push(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`PoamItemOrigin`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<PoamItemOrigin, BuildError> {
        Ok(PoamItemOrigin {
            actors: self.actors,
        })
    }
}
impl PoamItemOrigin {
    /// Return a new builder for this type.
    pub fn builder() -> PoamItemOriginBuilder {
        PoamItemOriginBuilder::new()
    }
}
///Relates the poam-item to referenced finding(s).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RelatedFinding {
    ///A machine-oriented identifier reference to a finding defined in the list of findings.
    pub finding_uuid: uuid::Uuid,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`RelatedFinding`].

Construct via [`RelatedFinding::builder()`], chain setters, then call [`RelatedFindingBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct RelatedFindingBuilder {
    finding_uuid: Option<uuid::Uuid>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl RelatedFindingBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            finding_uuid: None,
            remarks: None,
        }
    }
}
impl Default for RelatedFindingBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl RelatedFindingBuilder {
    ///Set the `finding-uuid` field.
    pub fn finding_uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.finding_uuid = Some(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`RelatedFinding`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<RelatedFinding, BuildError> {
        let finding_uuid = self
            .finding_uuid
            .ok_or(BuildError::MissingField("finding-uuid"))?;
        Ok(RelatedFinding {
            finding_uuid,
            remarks: self.remarks,
        })
    }
}
impl RelatedFinding {
    /// Return a new builder for this type.
    pub fn builder() -> RelatedFindingBuilder {
        RelatedFindingBuilder::new()
    }
}
///Describes an individual POA&M item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct PoamItem {
    ///A machine-oriented, globally unique identifier with instance scope that can be used to reference this POA&M item entry in this OSCAL instance. This UUID should be assigned per-subject, which means it should be consistently used to identify the same subject across revisions of the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<uuid::Uuid>,
    ///The title or name for this POA&M item .
    pub title: crate::primitives::MarkupLine,
    ///A human-readable description of POA&M item.
    pub description: crate::primitives::MarkupMultiline,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<Property>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    ///Identifies the source of the finding, such as a tool or person.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub origins: Vec<PoamItemOrigin>,
    ///Relates the poam-item to referenced finding(s).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_findings: Vec<RelatedFinding>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_observations: Vec<RelatedObservation>,
    ///
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_risks: Vec<AssociatedRisk>,
    ///
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<crate::primitives::MarkupMultiline>,
}
/**Builder for [`PoamItem`].

Construct via [`PoamItem::builder()`], chain setters, then call [`PoamItemBuilder::build()`].*/
#[must_use]
#[derive(Debug)]
pub struct PoamItemBuilder {
    uuid: Option<uuid::Uuid>,
    title: Option<crate::primitives::MarkupLine>,
    description: Option<crate::primitives::MarkupMultiline>,
    props: Vec<Property>,
    links: Vec<Link>,
    origins: Vec<PoamItemOrigin>,
    related_findings: Vec<RelatedFinding>,
    related_observations: Vec<RelatedObservation>,
    related_risks: Vec<AssociatedRisk>,
    remarks: Option<crate::primitives::MarkupMultiline>,
}
impl PoamItemBuilder {
    /// Create an empty builder with all fields unset.
    pub fn new() -> Self {
        Self {
            uuid: None,
            title: None,
            description: None,
            props: Vec::new(),
            links: Vec::new(),
            origins: Vec::new(),
            related_findings: Vec::new(),
            related_observations: Vec::new(),
            related_risks: Vec::new(),
            remarks: None,
        }
    }
}
impl Default for PoamItemBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl PoamItemBuilder {
    ///Set the `uuid` field.
    pub fn uuid(mut self, v: impl Into<uuid::Uuid>) -> Self {
        self.uuid = Some(v.into());
        self
    }
    ///Set the `title` field.
    pub fn title(mut self, v: impl Into<crate::primitives::MarkupLine>) -> Self {
        self.title = Some(v.into());
        self
    }
    ///Set the `description` field.
    pub fn description(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.description = Some(v.into());
        self
    }
    ///Append one entry to the `props` collection.
    pub fn props(mut self, v: impl Into<Property>) -> Self {
        self.props.push(v.into());
        self
    }
    ///Append one entry to the `links` collection.
    pub fn links(mut self, v: impl Into<Link>) -> Self {
        self.links.push(v.into());
        self
    }
    ///Append one entry to the `origins` collection.
    pub fn origins(mut self, v: impl Into<PoamItemOrigin>) -> Self {
        self.origins.push(v.into());
        self
    }
    ///Append one entry to the `related-findings` collection.
    pub fn related_findings(mut self, v: impl Into<RelatedFinding>) -> Self {
        self.related_findings.push(v.into());
        self
    }
    ///Append one entry to the `related-observations` collection.
    pub fn related_observations(mut self, v: impl Into<RelatedObservation>) -> Self {
        self.related_observations.push(v.into());
        self
    }
    ///Append one entry to the `related-risks` collection.
    pub fn related_risks(mut self, v: impl Into<AssociatedRisk>) -> Self {
        self.related_risks.push(v.into());
        self
    }
    ///Set the `remarks` field.
    pub fn remarks(mut self, v: impl Into<crate::primitives::MarkupMultiline>) -> Self {
        self.remarks = Some(v.into());
        self
    }
    ///Consume the builder and return a fully constructed [`PoamItem`].
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::MissingField`] if any required field was not set.
    pub fn build(self) -> ::core::result::Result<PoamItem, BuildError> {
        let title = self.title.ok_or(BuildError::MissingField("title"))?;
        let description = self
            .description
            .ok_or(BuildError::MissingField("description"))?;
        Ok(PoamItem {
            uuid: self.uuid,
            title,
            description,
            props: self.props,
            links: self.links,
            origins: self.origins,
            related_findings: self.related_findings,
            related_observations: self.related_observations,
            related_risks: self.related_risks,
            remarks: self.remarks,
        })
    }
}
impl PoamItem {
    /// Return a new builder for this type.
    pub fn builder() -> PoamItemBuilder {
        PoamItemBuilder::new()
    }
}
