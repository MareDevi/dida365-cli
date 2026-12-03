//! Project, project group, column, and tag models.

use serde::{Deserialize, Serialize};

use crate::models::common::{ProjectKind, TagType, ViewMode};
use crate::models::task::Task;

/// A Dida365 project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    /// Project identifier.
    #[serde(default)]
    pub id: String,
    /// Project name.
    #[serde(default)]
    pub name: String,
    /// Project color, e.g. `#F18181`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Order value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// Whether the project is closed.
    #[serde(default)]
    pub closed: bool,
    /// Identifier of the project group this project belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    /// View mode: list, kanban, or timeline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_mode: Option<ViewMode>,
    /// Permission: `read`, `write`, or `comment`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission: Option<String>,
    /// Project kind: `TASK` or `NOTE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ProjectKind>,
}

/// Pagination for `GET /open/v1/project`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectListQuery {
    /// Zero-based result offset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Maximum number of projects to return.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// Request body for `POST /open/v1/project`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectRequest {
    /// Name of the project.
    pub name: String,
    /// Color of the project, e.g. `#F18181`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Sort order value of the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// View mode: list, kanban, or timeline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_mode: Option<ViewMode>,
    /// Project kind: `TASK` or `NOTE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ProjectKind>,
}

/// Request body for `POST /open/v1/project/{projectId}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectRequest {
    /// Name of the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Color of the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Sort order value of the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// View mode: list, kanban, or timeline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_mode: Option<ViewMode>,
    /// Project kind: `TASK` or `NOTE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ProjectKind>,
}

/// A member of a project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMember {
    /// Member account name.
    #[serde(default)]
    pub username: String,
    /// Member display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Whether the member is the current user.
    #[serde(default, rename = "self")]
    pub self_member: bool,
}

/// A kanban column of a project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Column {
    /// Column identifier.
    #[serde(default)]
    pub id: String,
    /// Project identifier.
    #[serde(default)]
    pub project_id: String,
    /// Column name.
    #[serde(default)]
    pub name: String,
    /// Order value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
}

/// Request body for `POST /open/v1/project/{projectId}/column`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateColumnRequest {
    /// Column name.
    pub name: String,
}

/// Request body for `POST /open/v1/project/{projectId}/column/{columnId}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateColumnRequest {
    /// Column name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// A project together with its undone tasks and columns.
///
/// The `inbox` pseudo-project may omit or truncate the `project` object.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectData {
    /// Project info; absent or minimal for `inbox`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<Project>,
    /// Undone tasks under the project.
    #[serde(default)]
    pub tasks: Vec<Task>,
    /// Columns under the project.
    #[serde(default)]
    pub columns: Vec<Column>,
}

/// A project group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenProjectGroup {
    /// Project group identifier.
    #[serde(default)]
    pub id: String,
    /// Project group name.
    #[serde(default)]
    pub name: String,
    /// Sort order value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// Whether to show all projects in the group.
    #[serde(default)]
    pub show_all: bool,
    /// View mode: list, kanban, or timeline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_mode: Option<ViewMode>,
}

/// Request body for `POST /open/v1/project/group`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectGroupRequest {
    /// Project group name (max 64 chars).
    pub name: String,
}

/// Request body for `POST /open/v1/project/group/{projectGroupId}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectGroupRequest {
    /// Project group name (max 64 chars).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// A Dida365 tag.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenTag {
    /// Tag name.
    #[serde(default)]
    pub name: String,
    /// Tag label.
    #[serde(default)]
    pub label: String,
    /// Sort order value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// Tag color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Parent tag name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Tag type: personal `1`, team `2`.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub tag_type: Option<TagType>,
}

/// Request body for `POST /open/v1/tag`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTagRequest {
    /// Tag name (max 64 chars, lowercase, trimmed).
    pub name: String,
    /// Tag label (max 64 chars, must match `name` when lowercased).
    pub label: String,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn project_deserializes_documented_shape() {
        let project: Project = serde_json::from_value(json!({
            "id": "6226ff9877acee87727f6bca",
            "name": "project name",
            "color": "#F18181",
            "sortOrder": 3,
            "closed": false,
            "groupId": "6436176a47fd2e05f26ef56e",
            "viewMode": "kanban",
            "permission": "write",
            "kind": "NOTE"
        }))
        .expect("deserialize project");

        assert_eq!(project.id, "6226ff9877acee87727f6bca");
        assert_eq!(project.name, "project name");
        assert_eq!(project.color.as_deref(), Some("#F18181"));
        assert_eq!(project.sort_order, Some(3));
        assert!(!project.closed);
        assert_eq!(
            project.group_id.as_deref(),
            Some("6436176a47fd2e05f26ef56e")
        );
        assert_eq!(project.view_mode, Some(ViewMode::Kanban));
        assert_eq!(project.permission.as_deref(), Some("write"));
        assert_eq!(project.kind, Some(ProjectKind::Note));
    }

    #[test]
    fn project_tolerates_sparse_responses() {
        let project: Project = serde_json::from_value(json!({"id": "p1"})).expect("sparse");
        assert_eq!(project.id, "p1");
        assert_eq!(
            project,
            Project {
                id: "p1".to_string(),
                ..Project::default()
            }
        );

        let project: Project = serde_json::from_value(json!({})).expect("empty object");
        assert_eq!(project, Project::default());
    }

    #[test]
    fn project_list_query_skips_absent_fields() {
        let query = ProjectListQuery::default();
        assert_eq!(serde_json::to_value(&query).expect("serialize"), json!({}));

        let query = ProjectListQuery {
            offset: Some(0),
            limit: Some(200),
        };
        assert_eq!(
            serde_json::to_value(&query).expect("serialize"),
            json!({"offset": 0, "limit": 200})
        );
    }

    #[test]
    fn project_requests_skip_absent_optional_fields() {
        let request = CreateProjectRequest {
            name: "Project".to_string(),
            ..CreateProjectRequest::default()
        };
        assert_eq!(
            serde_json::to_value(&request).expect("serialize"),
            json!({"name": "Project"})
        );

        let request = UpdateProjectRequest {
            name: Some("Renamed".to_string()),
            view_mode: Some(ViewMode::Timeline),
            ..UpdateProjectRequest::default()
        };
        assert_eq!(
            serde_json::to_value(&request).expect("serialize"),
            json!({"name": "Renamed", "viewMode": "timeline"})
        );

        let request = CreateProjectGroupRequest::default();
        assert_eq!(
            serde_json::to_value(&request).expect("serialize"),
            json!({"name": ""})
        );
        let request = UpdateProjectGroupRequest::default();
        assert_eq!(
            serde_json::to_value(&request).expect("serialize"),
            json!({})
        );
    }

    #[test]
    fn project_member_maps_self_field() {
        let member: ProjectMember = serde_json::from_value(json!({
            "username": "member@example.com",
            "displayName": "Project member",
            "self": true
        }))
        .expect("deserialize member");
        assert_eq!(member.username, "member@example.com");
        assert_eq!(member.display_name.as_deref(), Some("Project member"));
        assert!(member.self_member);
        assert_eq!(
            serde_json::to_value(&member).expect("serialize"),
            json!({
                "username": "member@example.com",
                "displayName": "Project member",
                "self": true
            })
        );
    }

    #[test]
    fn project_data_deserializes_inbox_and_columns() {
        let data: ProjectData = serde_json::from_value(json!({
            "tasks": [{"id": "t1"}],
            "columns": [{"id": "c1", "projectId": "p1", "name": "Todo", "sortOrder": 0}]
        }))
        .expect("inbox data");
        assert!(data.project.is_none());
        assert_eq!(data.tasks.len(), 1);
        assert_eq!(data.tasks[0].id, "t1");
        assert_eq!(data.tasks[0].title, "");
        assert_eq!(data.columns.len(), 1);
        assert_eq!(data.columns[0].name, "Todo");
        assert_eq!(data.columns[0].sort_order, Some(0));
    }

    #[test]
    fn project_group_and_tag_deserialize() {
        let group: OpenProjectGroup = serde_json::from_value(json!({
            "id": "group-1",
            "name": "Group Name",
            "sortOrder": 0,
            "showAll": true,
            "viewMode": "list"
        }))
        .expect("group");
        assert_eq!(group.id, "group-1");
        assert_eq!(group.name, "Group Name");
        assert_eq!(group.sort_order, Some(0));
        assert!(group.show_all);
        assert_eq!(group.view_mode, Some(ViewMode::List));

        let tag: OpenTag = serde_json::from_value(json!({
            "name": "work",
            "label": "work",
            "sortOrder": 0,
            "color": "#F18181",
            "parent": "root",
            "type": 2
        }))
        .expect("tag");
        assert_eq!(tag.name, "work");
        assert_eq!(tag.label, "work");
        assert_eq!(tag.sort_order, Some(0));
        assert_eq!(tag.color.as_deref(), Some("#F18181"));
        assert_eq!(tag.parent.as_deref(), Some("root"));
        assert_eq!(tag.tag_type, Some(TagType::Team));

        let tag: OpenTag = serde_json::from_value(json!({"name": "plain"})).expect("sparse tag");
        assert_eq!(tag.label, "");
        assert!(tag.tag_type.is_none());
        assert_eq!(
            serde_json::to_value(&tag).expect("serialize"),
            json!({"name": "plain", "label": ""})
        );
    }

    #[test]
    fn column_requests_serialize() {
        let request = CreateColumnRequest {
            name: "Todo".to_string(),
        };
        assert_eq!(
            serde_json::to_value(&request).expect("serialize"),
            json!({"name": "Todo"})
        );
        let request = UpdateColumnRequest { name: None };
        assert_eq!(
            serde_json::to_value(&request).expect("serialize"),
            json!({})
        );

        let tag_request = CreateTagRequest {
            name: "urgent".to_string(),
            label: "Urgent".to_string(),
        };
        assert_eq!(
            serde_json::to_value(&tag_request).expect("serialize"),
            json!({"name": "urgent", "label": "Urgent"})
        );
    }
}
