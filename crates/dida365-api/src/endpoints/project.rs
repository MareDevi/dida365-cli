//! Project, project group, column, and tag endpoints.

use crate::client::DidaClient;
use crate::error::DidaError;
use crate::models::{
    Column, CreateColumnRequest, CreateProjectGroupRequest, CreateProjectRequest, CreateTagRequest,
    OpenProjectGroup, OpenTag, Project, ProjectData, ProjectListQuery, ProjectMember,
    UpdateColumnRequest, UpdateProjectGroupRequest, UpdateProjectRequest,
};

/// Maximum length of a project group name.
const PROJECT_GROUP_NAME_MAX_CHARS: usize = 64;
/// Maximum length of a kanban column name.
const COLUMN_NAME_MAX_CHARS: usize = 1000;
/// Maximum length of a tag name or label.
const TAG_NAME_MAX_CHARS: usize = 64;

/// List the authenticated user's projects.
///
/// `GET /open/v1/project` accepts optional `offset` and `limit` query parameters.
pub async fn list_projects(
    client: &DidaClient,
    query: &ProjectListQuery,
) -> Result<Vec<Project>, DidaError> {
    client.get_json_with_query("/open/v1/project", query).await
}

/// Fetch a single project by identifier.
pub async fn get_project(client: &DidaClient, project_id: &str) -> Result<Project, DidaError> {
    validate_id("project id", project_id)?;
    client
        .get_json(&format!("/open/v1/project/{project_id}"))
        .await
}

/// Fetch a project together with its undone tasks and columns.
///
/// Pass `"inbox"` as `project_id` to read the inbox pseudo-project.
pub async fn get_project_data(
    client: &DidaClient,
    project_id: &str,
) -> Result<ProjectData, DidaError> {
    validate_id("project id", project_id)?;
    client
        .get_json(&format!("/open/v1/project/{project_id}/data"))
        .await
}

/// List the members of a project.
pub async fn get_project_members(
    client: &DidaClient,
    project_id: &str,
) -> Result<Vec<ProjectMember>, DidaError> {
    validate_id("project id", project_id)?;
    client
        .get_json(&format!("/open/v1/project/{project_id}/members"))
        .await
}

/// Create a project.
pub async fn create_project(
    client: &DidaClient,
    request: &CreateProjectRequest,
) -> Result<Project, DidaError> {
    client.post_json("/open/v1/project", request).await
}

/// Update a project.
pub async fn update_project(
    client: &DidaClient,
    project_id: &str,
    request: &UpdateProjectRequest,
) -> Result<Project, DidaError> {
    validate_id("project id", project_id)?;
    client
        .post_json(&format!("/open/v1/project/{project_id}"), request)
        .await
}

/// Delete a project.
pub async fn delete_project(client: &DidaClient, project_id: &str) -> Result<(), DidaError> {
    validate_id("project id", project_id)?;
    client
        .delete_empty(&format!("/open/v1/project/{project_id}"))
        .await
}

/// List the authenticated user's project groups.
pub async fn list_project_groups(client: &DidaClient) -> Result<Vec<OpenProjectGroup>, DidaError> {
    client.get_json("/open/v1/project/group").await
}

/// Create a project group.
///
/// The name must be non-empty and at most 64 characters.
pub async fn create_project_group(
    client: &DidaClient,
    request: &CreateProjectGroupRequest,
) -> Result<OpenProjectGroup, DidaError> {
    validate_name(
        "project group name",
        &request.name,
        PROJECT_GROUP_NAME_MAX_CHARS,
    )?;
    client.post_json("/open/v1/project/group", request).await
}

/// Update a project group.
///
/// A provided name must be at most 64 characters.
pub async fn update_project_group(
    client: &DidaClient,
    group_id: &str,
    request: &UpdateProjectGroupRequest,
) -> Result<OpenProjectGroup, DidaError> {
    validate_id("project group id", group_id)?;
    if let Some(name) = &request.name {
        validate_name("project group name", name, PROJECT_GROUP_NAME_MAX_CHARS)?;
    }
    client
        .post_json(&format!("/open/v1/project/group/{group_id}"), request)
        .await
}

/// Delete a project group.
pub async fn delete_project_group(client: &DidaClient, group_id: &str) -> Result<(), DidaError> {
    validate_id("project group id", group_id)?;
    client
        .delete_empty(&format!("/open/v1/project/group/{group_id}"))
        .await
}

/// List the columns of a project.
pub async fn list_columns(client: &DidaClient, project_id: &str) -> Result<Vec<Column>, DidaError> {
    validate_id("project id", project_id)?;
    client
        .get_json(&format!("/open/v1/project/{project_id}/column"))
        .await
}

/// Create a column in a project.
///
/// The name must be non-empty and at most 1000 characters.
pub async fn create_column(
    client: &DidaClient,
    project_id: &str,
    request: &CreateColumnRequest,
) -> Result<Column, DidaError> {
    validate_id("project id", project_id)?;
    validate_name("column name", &request.name, COLUMN_NAME_MAX_CHARS)?;
    client
        .post_json(&format!("/open/v1/project/{project_id}/column"), request)
        .await
}

/// Update a column in a project.
///
/// A provided name must be at most 1000 characters.
pub async fn update_column(
    client: &DidaClient,
    project_id: &str,
    column_id: &str,
    request: &UpdateColumnRequest,
) -> Result<Column, DidaError> {
    validate_id("project id", project_id)?;
    validate_id("column id", column_id)?;
    if let Some(name) = &request.name {
        validate_name("column name", name, COLUMN_NAME_MAX_CHARS)?;
    }
    client
        .post_json(
            &format!("/open/v1/project/{project_id}/column/{column_id}"),
            request,
        )
        .await
}

/// List the authenticated user's tags.
pub async fn list_tags(client: &DidaClient) -> Result<Vec<OpenTag>, DidaError> {
    client.get_json("/open/v1/tag").await
}

/// Create a tag.
///
/// The name must be trimmed, lowercase, non-empty, and at most 64 characters.
/// The label must be non-empty, at most 64 characters, and match the name when
/// lowercased.
pub async fn create_tag(
    client: &DidaClient,
    request: &CreateTagRequest,
) -> Result<OpenTag, DidaError> {
    validate_tag(request)?;
    client.post_json("/open/v1/tag", request).await
}

fn validate_name(label: &str, value: &str, max_chars: usize) -> Result<(), DidaError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(DidaError::InvalidInput(format!(
            "{label} must not be empty"
        )));
    }
    if trimmed.chars().count() > max_chars {
        return Err(DidaError::InvalidInput(format!(
            "{label} must be at most {max_chars} characters"
        )));
    }
    Ok(())
}

fn validate_id(label: &str, value: &str) -> Result<(), DidaError> {
    if value.trim().is_empty() {
        return Err(DidaError::InvalidInput(format!(
            "{label} must not be empty"
        )));
    }
    Ok(())
}

fn validate_tag(request: &CreateTagRequest) -> Result<(), DidaError> {
    validate_name("tag name", &request.name, TAG_NAME_MAX_CHARS)?;
    if request.name != request.name.trim() {
        return Err(DidaError::InvalidInput(
            "tag name must not have leading or trailing whitespace".to_string(),
        ));
    }
    if request.name != request.name.to_lowercase() {
        return Err(DidaError::InvalidInput(
            "tag name must be lowercase".to_string(),
        ));
    }

    validate_name("tag label", &request.label, TAG_NAME_MAX_CHARS)?;
    if request.label.to_lowercase() != request.name {
        return Err(DidaError::InvalidInput(
            "tag label must match the tag name when lowercased".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::matchers::{body_json, header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::models::{ProjectKind, ViewMode};

    fn client(server: &MockServer) -> DidaClient {
        DidaClient::with_base_urls("tok", server.uri(), server.uri())
    }

    fn project_json() -> serde_json::Value {
        json!({
            "id": "p1",
            "name": "Project",
            "color": "#F18181",
            "sortOrder": 0,
            "closed": false,
            "groupId": "g1",
            "viewMode": "list",
            "permission": "write",
            "kind": "TASK"
        })
    }

    fn long_name(max: usize) -> String {
        "a".repeat(max + 1)
    }

    #[tokio::test]
    async fn list_projects_sends_query_parameters() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project"))
            .and(header("authorization", "Bearer tok"))
            .and(query_param("offset", "10"))
            .and(query_param("limit", "5"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([project_json()])))
            .mount(&server)
            .await;

        let query = ProjectListQuery {
            offset: Some(10),
            limit: Some(5),
        };
        let projects = list_projects(&client(&server), &query)
            .await
            .expect("list projects");
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].id, "p1");
        assert_eq!(projects[0].view_mode, Some(ViewMode::List));
        assert_eq!(projects[0].kind, Some(ProjectKind::Task));
    }

    #[tokio::test]
    async fn list_projects_omits_absent_query_parameters() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .expect(1)
            .mount(&server)
            .await;

        let projects = list_projects(&client(&server), &ProjectListQuery::default())
            .await
            .expect("list projects");
        assert!(projects.is_empty());
    }

    #[tokio::test]
    async fn get_project_uses_path_and_parses_response() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/p1"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(project_json()))
            .mount(&server)
            .await;

        let project = get_project(&client(&server), "p1")
            .await
            .expect("get project");
        assert_eq!(project.name, "Project");
        assert_eq!(project.group_id.as_deref(), Some("g1"));
        assert_eq!(project.permission.as_deref(), Some("write"));
    }

    #[tokio::test]
    async fn get_project_data_supports_inbox() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/inbox/data"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "tasks": [{"id": "t1", "title": "Task"}],
                "columns": [{"id": "c1", "projectId": "inbox", "name": "Todo", "sortOrder": 0}]
            })))
            .mount(&server)
            .await;

        let data = get_project_data(&client(&server), "inbox")
            .await
            .expect("project data");
        assert!(data.project.is_none());
        assert_eq!(data.tasks.len(), 1);
        assert_eq!(data.tasks[0].id, "t1");
        assert_eq!(data.tasks[0].title, "Task");
        assert_eq!(data.columns[0].name, "Todo");
    }

    #[tokio::test]
    async fn get_project_data_parses_project_object() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/p1/data"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "project": project_json(),
                "tasks": [],
                "columns": []
            })))
            .mount(&server)
            .await;

        let data = get_project_data(&client(&server), "p1")
            .await
            .expect("project data");
        let project = data.project.expect("project");
        assert_eq!(project.name, "Project");
    }

    #[tokio::test]
    async fn get_project_members_parses_self_flag() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/p1/members"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"username": "me@example.com", "displayName": "Me", "self": true},
                {"username": "other@example.com", "displayName": "Other", "self": false}
            ])))
            .mount(&server)
            .await;

        let members = get_project_members(&client(&server), "p1")
            .await
            .expect("members");
        assert_eq!(members.len(), 2);
        assert!(members[0].self_member);
        assert!(!members[1].self_member);
        assert_eq!(members[0].display_name.as_deref(), Some("Me"));
    }

    #[tokio::test]
    async fn create_project_posts_json_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/project"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({
                "name": "Project",
                "color": "#F18181",
                "sortOrder": 3,
                "viewMode": "kanban",
                "kind": "NOTE"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(project_json()))
            .mount(&server)
            .await;

        let request = CreateProjectRequest {
            name: "Project".to_string(),
            color: Some("#F18181".to_string()),
            sort_order: Some(3),
            view_mode: Some(ViewMode::Kanban),
            kind: Some(ProjectKind::Note),
        };
        let project = create_project(&client(&server), &request)
            .await
            .expect("create project");
        assert_eq!(project.id, "p1");
    }

    #[tokio::test]
    async fn update_project_posts_partial_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/project/p1"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({"name": "Renamed"})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "p1",
                "name": "Renamed"
            })))
            .mount(&server)
            .await;

        let request = UpdateProjectRequest {
            name: Some("Renamed".to_string()),
            ..UpdateProjectRequest::default()
        };
        let project = update_project(&client(&server), "p1", &request)
            .await
            .expect("update project");
        assert_eq!(project.name, "Renamed");
    }

    #[tokio::test]
    async fn delete_project_accepts_empty_success() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open/v1/project/p1"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        delete_project(&client(&server), "p1")
            .await
            .expect("delete project");
    }

    #[tokio::test]
    async fn list_project_groups_parses_response() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/group"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
                "id": "g1",
                "name": "Group",
                "sortOrder": 1,
                "showAll": true,
                "viewMode": "timeline"
            }])))
            .mount(&server)
            .await;

        let groups = list_project_groups(&client(&server)).await.expect("groups");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].name, "Group");
        assert!(groups[0].show_all);
        assert_eq!(groups[0].view_mode, Some(ViewMode::Timeline));
    }

    #[tokio::test]
    async fn create_project_group_posts_name() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/project/group"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({"name": "Group Name"})))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"id": "g1", "name": "Group Name", "sortOrder": 0})),
            )
            .mount(&server)
            .await;

        let request = CreateProjectGroupRequest {
            name: "Group Name".to_string(),
        };
        let group = create_project_group(&client(&server), &request)
            .await
            .expect("create group");
        assert_eq!(group.id, "g1");
        assert_eq!(group.name, "Group Name");
        assert_eq!(group.sort_order, Some(0));
        assert!(!group.show_all);
    }

    #[tokio::test]
    async fn create_project_group_validates_name() {
        let offline = DidaClient::new("tok");
        for name in [String::new(), "   ".to_string(), long_name(64)] {
            let request = CreateProjectGroupRequest { name };
            assert!(matches!(
                create_project_group(&offline, &request).await,
                Err(DidaError::InvalidInput(_))
            ));
        }

        let server = MockServer::start().await;
        let name = "a".repeat(64);
        Mock::given(method("POST"))
            .and(path("/open/v1/project/group"))
            .and(body_json(json!({"name": name})))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"id": "g1", "name": name, "sortOrder": 0})),
            )
            .mount(&server)
            .await;
        let request = CreateProjectGroupRequest { name: name.clone() };
        let group = create_project_group(&client(&server), &request)
            .await
            .expect("64-char name is accepted");
        assert_eq!(group.name, name);
    }

    #[tokio::test]
    async fn update_project_group_posts_body_and_validates_name() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/project/group/g1"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({"name": "Renamed"})))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"id": "g1", "name": "Renamed", "sortOrder": 0})),
            )
            .mount(&server)
            .await;

        let request = UpdateProjectGroupRequest {
            name: Some("Renamed".to_string()),
        };
        let group = update_project_group(&client(&server), "g1", &request)
            .await
            .expect("update group");
        assert_eq!(group.name, "Renamed");

        let too_long = UpdateProjectGroupRequest {
            name: Some(long_name(64)),
        };
        assert!(matches!(
            update_project_group(&DidaClient::new("tok"), "g1", &too_long).await,
            Err(DidaError::InvalidInput(_))
        ));

        let empty = UpdateProjectGroupRequest {
            name: Some("  ".to_string()),
        };
        assert!(matches!(
            update_project_group(&DidaClient::new("tok"), "g1", &empty).await,
            Err(DidaError::InvalidInput(_))
        ));
    }

    #[tokio::test]
    async fn delete_project_group_uses_group_path() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open/v1/project/group/g1"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        delete_project_group(&client(&server), "g1")
            .await
            .expect("delete group");
    }

    #[tokio::test]
    async fn list_columns_parses_response() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/p1/column"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"id": "c1", "projectId": "p1", "name": "Todo", "sortOrder": 0}
            ])))
            .mount(&server)
            .await;

        let columns = list_columns(&client(&server), "p1").await.expect("columns");
        assert_eq!(columns.len(), 1);
        assert_eq!(columns[0].id, "c1");
        assert_eq!(columns[0].project_id, "p1");
        assert_eq!(columns[0].sort_order, Some(0));
    }

    #[tokio::test]
    async fn create_column_posts_name_and_validates_length() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/project/p1/column"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({"name": "Todo"})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "c1", "projectId": "p1", "name": "Todo", "sortOrder": 0
            })))
            .mount(&server)
            .await;

        let request = CreateColumnRequest {
            name: "Todo".to_string(),
        };
        let column = create_column(&client(&server), "p1", &request)
            .await
            .expect("create column");
        assert_eq!(column.name, "Todo");

        for name in [String::new(), long_name(1000)] {
            let request = CreateColumnRequest { name };
            assert!(matches!(
                create_column(&DidaClient::new("tok"), "p1", &request).await,
                Err(DidaError::InvalidInput(_))
            ));
        }
    }

    #[tokio::test]
    async fn update_column_posts_name_and_validates_length() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/project/p1/column/c1"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({"name": "Doing"})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "c1", "projectId": "p1", "name": "Doing", "sortOrder": 0
            })))
            .mount(&server)
            .await;

        let request = UpdateColumnRequest {
            name: Some("Doing".to_string()),
        };
        let column = update_column(&client(&server), "p1", "c1", &request)
            .await
            .expect("update column");
        assert_eq!(column.name, "Doing");

        let too_long = UpdateColumnRequest {
            name: Some(long_name(1000)),
        };
        assert!(matches!(
            update_column(&DidaClient::new("tok"), "p1", "c1", &too_long).await,
            Err(DidaError::InvalidInput(_))
        ));
    }

    #[tokio::test]
    async fn list_tags_parses_type_field() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/tag"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"name": "work", "label": "Work", "sortOrder": 0, "color": "#F18181", "type": 1},
                {"name": "team", "label": "team", "type": 2}
            ])))
            .mount(&server)
            .await;

        let tags = list_tags(&client(&server)).await.expect("tags");
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].name, "work");
        assert_eq!(tags[0].label, "Work");
        assert_eq!(tags[0].tag_type, Some(crate::models::TagType::Personal));
        assert_eq!(tags[1].tag_type, Some(crate::models::TagType::Team));
        assert!(tags[1].color.is_none());
    }

    #[tokio::test]
    async fn create_tag_posts_body_and_validates_input() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/tag"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({"name": "urgent", "label": "Urgent"})))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"name": "urgent", "label": "Urgent", "type": 1})),
            )
            .mount(&server)
            .await;

        let request = CreateTagRequest {
            name: "urgent".to_string(),
            label: "Urgent".to_string(),
        };
        let tag = create_tag(&client(&server), &request)
            .await
            .expect("create tag");
        assert_eq!(tag.name, "urgent");
        assert_eq!(tag.label, "Urgent");
        assert_eq!(tag.tag_type, Some(crate::models::TagType::Personal));

        let invalid = [
            CreateTagRequest {
                name: String::new(),
                label: String::new(),
            },
            CreateTagRequest {
                name: "Urgent".to_string(),
                label: "Urgent".to_string(),
            },
            CreateTagRequest {
                name: " urgent".to_string(),
                label: " urgent".to_string(),
            },
            CreateTagRequest {
                name: "urgent ".to_string(),
                label: "urgent ".to_string(),
            },
            CreateTagRequest {
                name: long_name(64),
                label: long_name(64),
            },
            CreateTagRequest {
                name: "urgent".to_string(),
                label: "other".to_string(),
            },
            CreateTagRequest {
                name: "urgent".to_string(),
                label: String::new(),
            },
            CreateTagRequest {
                name: "urgent".to_string(),
                label: long_name(64),
            },
        ];
        for request in invalid {
            assert!(
                matches!(
                    create_tag(&DidaClient::new("tok"), &request).await,
                    Err(DidaError::InvalidInput(_))
                ),
                "expected validation failure for {request:?}"
            );
        }
    }

    #[tokio::test]
    async fn rejects_blank_ids_without_sending_requests() {
        let client = DidaClient::new("tok");
        assert!(matches!(
            get_project(&client, " ").await,
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            get_project_data(&client, "").await,
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            get_project_members(&client, "").await,
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            delete_project(&client, "").await,
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            delete_project_group(&client, "").await,
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            update_project_group(&client, "", &UpdateProjectGroupRequest { name: None }).await,
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            list_columns(&client, "").await,
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            create_column(
                &client,
                "",
                &CreateColumnRequest {
                    name: "todo".to_string(),
                }
            )
            .await,
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            update_column(
                &client,
                "p1",
                "",
                &UpdateColumnRequest {
                    name: Some("doing".to_string()),
                }
            )
            .await,
            Err(DidaError::InvalidInput(_))
        ));
    }

    #[tokio::test]
    async fn maps_error_statuses() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/denied"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open/v1/tag"))
            .respond_with(ResponseTemplate::new(403))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/missing"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let client = client(&server);
        assert!(matches!(
            get_project(&client, "denied").await,
            Err(DidaError::Unauthorized)
        ));
        assert!(matches!(
            list_tags(&client).await,
            Err(DidaError::Forbidden)
        ));
        assert!(matches!(
            get_project(&client, "missing").await,
            Err(DidaError::NotFound)
        ));
    }
}
