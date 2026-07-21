use crate::data_query;
use crate::types::{App, Focus, SearchResult, SearchState};
use crossterm::event::{self, KeyCode, KeyEventKind};
use sqlx::SqlitePool;

async fn searchbar_event(code: event::KeyCode, app: &mut App, pool: &SqlitePool) {
    match code {
        KeyCode::Char(c) => {
            if app.search_state == SearchState::SearchTeacher {
                app.teacher_name.push(c);
            } else {
                app.course_name.push(c);
            }
        }
        KeyCode::Esc => app.should_quit = true,
        KeyCode::Left => {
            if app.focus == Focus::Searchbar {
                app.focus = Focus::Order;
            } else if app.focus == Focus::SortBy {
                app.focus = Focus::Searchbar;
            } else {
                app.focus = Focus::SortBy;
            }
        }
        KeyCode::Right => {
            if app.focus == Focus::Searchbar {
                app.focus = Focus::SortBy;
            } else if app.focus == Focus::SortBy {
                app.focus = Focus::Order;
            } else {
                app.focus = Focus::Searchbar;
            }
        }
        KeyCode::Up => {
            if app.focus == Focus::Searchbar {
                if app.search_state == SearchState::SearchTeacher {
                    app.search_state = SearchState::SearchCourse;
                } else {
                    app.search_state = SearchState::SearchTeacher;
                }
            } else if app.focus == Focus::SortBy {
                let len = app.sortby_content.len();
                app.sortby_idx += 1;
                app.sortby_idx %= len;
            } else {
                let len = app.order_content.len();
                app.order_idx += 1;
                app.order_idx %= len;
            }
        }
        KeyCode::Down => {
            if app.focus == Focus::Searchbar {
                if app.search_state == SearchState::SearchTeacher {
                    app.search_state = SearchState::SearchCourse;
                } else {
                    app.search_state = SearchState::SearchTeacher;
                }
            } else if app.focus == Focus::SortBy {
                let len = app.sortby_content.len();
                app.sortby_idx += len - 1;
                app.sortby_idx %= len;
            } else {
                let len = app.order_content.len();
                app.order_idx += len - 1;
                app.order_idx %= len;
            }
        }
        KeyCode::Backspace => {
            if app.search_state == SearchState::SearchTeacher {
                app.teacher_name.pop();
            } else {
                app.course_name.pop();
            }
        }
        KeyCode::Tab => {
            app.focus = if app.result_page == SearchResult::TeacherResult {
                Focus::TeacherArea
            } else {
                Focus::CriticArea
            };
        }
        KeyCode::Enter => {
            data_query::search_teacher(app, pool).await;
            app.result_page = SearchResult::TeacherResult;
            app.critic_offset = 0;
        }
        _ => {}
    }
}

async fn teacher_result_event(code: event::KeyCode, app: &mut App, pool: &SqlitePool) {
    match code {
        KeyCode::Esc => app.should_quit = true,
        KeyCode::Tab => app.focus = Focus::Searchbar,
        KeyCode::Up => {
            app.teacher_select = app.teacher_select.saturating_sub(1);
            app.teacher_offset = app.teacher_offset.saturating_sub(1);
        }
        KeyCode::Down => {
            let len = app.teacher_result.len();
            if app.teacher_select < len.saturating_sub(1) {
                app.teacher_select += 1;
            }
            if app.teacher_offset < len.saturating_sub(app.visible_teacher_count) {
                app.teacher_offset += 1;
            }
        }
        KeyCode::Enter => {
            app.result_page = SearchResult::CriticResult;
            app.focus = Focus::CriticArea;
            data_query::search_critic(app, pool).await;
        }
        _ => {}
    }
}

async fn critic_result_event(code: event::KeyCode, app: &mut App, pool: &SqlitePool) {
    match code {
        KeyCode::Esc => app.should_quit = true,
        KeyCode::Tab => app.focus = Focus::Searchbar,
        KeyCode::Char('q') => {
            app.result_page = SearchResult::TeacherResult;
            app.focus = Focus::TeacherArea;
            app.critic_offset = 0;
        }
        KeyCode::Left => {
            app.teacher_select = app.teacher_select.saturating_sub(1);
            app.teacher_offset = app.teacher_offset.saturating_sub(1);
            app.critic_offset = 0;
            data_query::search_critic(app, pool).await;
        }
        KeyCode::Right => {
            let len = app.teacher_result.len();
            if app.teacher_select < len.saturating_sub(1) {
                app.teacher_select += 1;
            }
            if app.teacher_offset < len.saturating_sub(app.visible_teacher_count) {
                app.teacher_offset += 1;
            }
            app.critic_offset = 0;
            data_query::search_critic(app, pool).await;
        }
        KeyCode::Up => {
            app.critic_offset = app.critic_offset.saturating_sub(1);
        }
        KeyCode::Down => {
            let len = app.critic_result.len();
            if app.critic_offset < len.saturating_sub(app.visible_critic_count) {
                app.critic_offset += 1;
            }
        }
        _ => {}
    }
}

pub async fn process_event(key: &event::KeyEvent, app: &mut App, pool: &SqlitePool) {
    if key.kind == KeyEventKind::Press {
        match app.focus {
            Focus::TeacherArea => teacher_result_event(key.code, app, pool).await,
            Focus::CriticArea => critic_result_event(key.code, app, pool).await,
            _ => searchbar_event(key.code, app, pool).await,
        }
    }
}
