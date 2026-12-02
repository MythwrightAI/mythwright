//! What the keeper follows for as long as the daemon runs: pages written
//! by agents, boards made and places taken away, each heard as it is said.

use serde_json::Value;

use crate::Topics;

fn said<'a>(data: &'a Value, key: &str) -> Option<&'a str> {
    data.get(key).and_then(Value::as_str)
}

impl Topics {
    /// Asks the agent that wrote a page of a project, as it writes it, to name the passages a moving picture would
    /// help most, where the project gives its pages visuals as they are written (`picked`): one page after another,
    /// in the order they were written.
    pub async fn follow_writers(self) {
        let mut heard = self.journal.follow_every(self.journal.now(), "topic.revised");
        while let Ok(event) = heard.next().await {
            let (Some(record), Some(by)) = (said(&event.data, "record"), said(&event.data, "by")) else {
                continue;
            };
            if by.starts_with("agent:") && event.data.get("project").is_some_and(Value::is_string) {
                self.written_by(record, by).await;
            }
        }
    }

    /// Gives a project with a board the table of its setting of visuals picked as its pages are written, beside the
    /// board (`picked`): each as its board is made, and every one there is as the node starts, which gives a project
    /// from before its row as the journal kept the setting.
    pub async fn follow_boards(self) {
        let mut heard = self.journal.follow_every(self.journal.now(), "collection.ensured");
        if let Ok(projects) = self.studio.projects.list().await {
            for project in projects {
                if matches!(
                    self.studio.collections.find(&project.id, studio::board::BOARD).await,
                    Ok(Some(_))
                ) {
                    let _ = self.given_written(&project.id).await;
                }
            }
        }
        while let Ok(event) = heard.next().await {
            if said(&event.data, "name") != Some(studio::board::BOARD) {
                continue;
            }
            if let Some(project) = said(&event.data, "project") {
                let _ = self.given_written(project).await;
            }
        }
    }

    /// Keeps every page somewhere there is as projects and workspaces are taken away: told by what is said of each,
    /// and asked again at once.
    pub async fn follow_places(self) {
        let mut heard = self.journal.follow_every(self.journal.now(), "project.removed,workspace.removed");
        while let Ok(event) = heard.next().await {
            let gone = event.data.get("workspace").and_then(Value::as_str).zip(said(&event.data, "to"));
            let _ = self.settle(gone.filter(|_| event.topic == "workspace.removed")).await;
        }
    }
}
