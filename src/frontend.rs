use crate::backend::process_event;
use crate::types::{App, Focus, SearchResult, SearchState, TeacherInfo};
use crossterm::{
    event, execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};

use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Flex, Layout, Rect},
    prelude::{Color, Span, Style},
    text::Line,
    widgets::{Bar, BarChart, Block, BorderType, Borders, Padding, Paragraph, Wrap},
};

use chrono::{DateTime, Local, Utc};
use std::io;

fn draw_searchbar(frame: &mut Frame, app: &App, layout: &[Rect]) {
    let search_content = match app.search_state {
        SearchState::SearchCourse => format!("名称: {}", app.course_name),
        SearchState::SearchTeacher => format!("名称: {}", app.teacher_name),
    };
    let searchbar = Paragraph::new(search_content).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(if app.focus == Focus::Searchbar {
                Color::Rgb(116, 199, 236)
            } else {
                Color::Rgb(203, 166, 247)
            }))
            .title(vec![
                Span::styled("按", Style::new().fg(Color::Rgb(203, 166, 247))),
                Span::styled(
                    if app.search_state == SearchState::SearchTeacher {
                        "教师名"
                    } else {
                        "课程名"
                    },
                    Style::new().fg(Color::Rgb(245, 224, 220)).bold(),
                ),
                Span::styled("搜索-↑↓", Style::new().fg(Color::Rgb(203, 166, 247))),
            ]),
    );
    let sort = Paragraph::new(app.sortby_content[app.sortby_idx])
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::LEFT | Borders::RIGHT)
                .border_type(BorderType::Thick)
                .border_style(Style::default().fg(if app.focus == Focus::SortBy {
                    Color::Rgb(116, 199, 236)
                } else {
                    Color::Rgb(245, 224, 220)
                }))
                .padding(Padding::vertical(1)),
        );
    let order = Paragraph::new(app.order_content[app.order_idx])
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::LEFT | Borders::RIGHT)
                .border_type(BorderType::Thick)
                .border_style(Style::default().fg(if app.focus == Focus::Order {
                    Color::Rgb(116, 199, 236)
                } else {
                    Color::Rgb(245, 224, 220)
                }))
                .padding(Padding::vertical(1)),
        );
    frame.render_widget(searchbar, layout[0]);
    frame.render_widget(sort, layout[1]);
    frame.render_widget(order, layout[2]);
}

fn draw_single_teacher(frame: &mut Frame, app: &App, layout: &[Rect], info: TeacherInfo) {
    let left_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Rgb(69, 71, 90)))
        .padding(Padding::horizontal(1));
    let left_layout = Layout::default()
        .direction(if app.result_page == SearchResult::TeacherResult {
            Direction::Horizontal
        } else {
            Direction::Vertical
        })
        .constraints(vec![Constraint::Length(29); 2])
        .split(left_block.inner(layout[0]));
    frame.render_widget(left_block, layout[0]);

    let teacher_paragraph = Paragraph::new(format!(
        "{}\n学院: {}\n总分: {:2}",
        info.name,
        info.dept,
        info.avg_total.unwrap()
    ))
    .block(Block::default().padding(Padding::vertical(2)))
    .alignment(Alignment::Center);
    frame.render_widget(teacher_paragraph, left_layout[0]);

    let pro = info.avg_pro.unwrap();
    let exp = info.avg_exp.unwrap();
    let frd = info.avg_frd.unwrap();
    let total = info.avg_total.unwrap();
    let barchart = BarChart::vertical(vec![
        Bar::with_label("专业", (pro * 100.0) as u64)
            .text_value(format!("{:.0}%", pro * 100.0 / total)),
        Bar::with_label("表达", (exp * 100.0) as u64)
            .text_value(format!("{:.0}%", exp * 100.0 / total)),
        Bar::with_label("友好", (frd * 100.0) as u64)
            .text_value(format!("{:.0}%", frd * 100.0 / total)),
    ])
    .max(500)
    .block(Block::default())
    .bar_width(if app.result_page == SearchResult::TeacherResult {
        9
    } else {
        6
    })
    .bar_style(Style::new().fg(Color::Rgb(137, 180, 250)));
    frame.render_widget(barchart, left_layout[1]);

    let courses: Vec<Line> = info
        .courses
        .split(',')
        .map(|s| Line::from(s.trim()))
        .collect();
    let course_block = Block::default()
        .title("曾授课")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Rgb(245, 224, 220)));
    let courses_paragraph = Paragraph::new(courses)
        .block(Block::default().borders(Borders::NONE))
        .alignment(Alignment::Center);
    frame.render_widget(courses_paragraph, course_block.inner(layout[1]));
    frame.render_widget(course_block, layout[1]);
}

fn draw_single_critic(frame: &mut Frame, app: &App, layout: &[Rect]) {
    for (i, item) in layout.iter().enumerate() {
        let idx = app.critic_offset + i;
        let critic = app.critic_result[idx].clone();
        let dt_utc: DateTime<Utc> = critic.time.parse().expect("时间解析错误");
        let dt_local = dt_utc.with_timezone(&Local);
        let critic_paragraph =
            Paragraph::new(format!("  {}\n标签:{}", critic.comment, critic.tags))
                .wrap(Wrap { trim: true })
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::new().fg(Color::Rgb(108, 112, 134)))
                        .title_top(
                            Line::raw(format!("评论者:{}", critic.user_name))
                                .left_aligned()
                                .style(Style::new().fg(Color::Rgb(245, 224, 220))),
                        )
                        .title_top(
                            Line::raw(format!(
                                "总分\\专业\\表达\\友好: {} \\ {} \\ {} \\ {}",
                                critic.total.unwrap(),
                                critic.pro.unwrap(),
                                critic.exp.unwrap(),
                                critic.frd.unwrap()
                            ))
                            .right_aligned()
                            .style(Style::new().fg(Color::Rgb(245, 224, 220))),
                        )
                        .title_bottom(
                            Line::raw(format!(
                                "赞\\踩: {} \\ {}",
                                critic.up_vote.unwrap(),
                                critic.down_vote.unwrap()
                            ))
                            .left_aligned()
                            .style(Style::new().fg(Color::Rgb(245, 224, 220))),
                        )
                        .title_bottom(
                            Line::raw(format!("{}", dt_local.format("%Y-%m-%d %H:%M:%S")))
                                .right_aligned()
                                .style(Style::new().fg(Color::Rgb(245, 224, 220))),
                        ),
                );
        frame.render_widget(critic_paragraph, *item);
    }
}

fn draw_critics(frame: &mut Frame, app: &mut App, layout: &[Rect]) {
    const H: u16 = 10;
    app.visible_critic_count = (layout[0].height / H) as usize;
    let result_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Length(H); app.visible_critic_count])
        .flex(Flex::Center)
        .split(layout[0]);

    draw_single_critic(frame, app, &result_layout);
}

fn draw_teacher_result(frame: &mut Frame, app: &App, layout: &[Rect]) {
    for (i, &layer) in layout.iter().enumerate() {
        let idx = app.teacher_offset + i;
        if idx >= app.teacher_result.len() {
            break;
        }

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(
                if app.teacher_select == idx && app.focus == Focus::TeacherArea {
                    Color::Rgb(180, 190, 254)
                } else {
                    Color::Rgb(147, 153, 178)
                },
            ))
            .padding(Padding::new(2, 2, 2, 2));

        let info = app.teacher_result[idx].clone();
        let single_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(70), Constraint::Fill(1)])
            .flex(Flex::Center)
            .split(block.inner(layer));
        frame.render_widget(block, layer);
        draw_single_teacher(frame, app, &single_layout, info);
    }
}

fn draw_critic_result(frame: &mut Frame, app: &mut App, layout: &[Rect]) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(180, 190, 254)))
        .padding(Padding::new(2, 2, 2, 2));

    let info = app.teacher_result[app.teacher_select].clone();
    let single_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(20), Constraint::Fill(1)])
        .flex(Flex::Center)
        .split(block.inner(layout[0]));
    frame.render_widget(block, layout[0]);
    draw_single_teacher(frame, app, &single_layout, info);

    let critics_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Rgb(137, 180, 250)))
        .padding(Padding::new(1, 1, 1, 1));
    draw_critics(frame, app, &[critics_block.inner(layout[1])]);
    frame.render_widget(critics_block, layout[1]);
}

fn draw_result(frame: &mut Frame, app: &mut App, layout: &[Rect]) {
    match app.result_page {
        SearchResult::TeacherResult => {
            const H: u16 = 15;
            app.visible_teacher_count = (layout[0].height / H) as usize;
            let result_layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints(vec![Constraint::Length(H); app.visible_teacher_count])
                .flex(Flex::Center)
                .split(layout[0]);

            draw_teacher_result(frame, app, &result_layout);
        }
        SearchResult::CriticResult => {
            let result_layout = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Max(33), Constraint::Fill(1)])
                .split(layout[0]);
            draw_critic_result(frame, app, &result_layout);
        }
    }
}

fn draw_ui(frame: &mut Frame, app: &mut App) {
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Max(5), Constraint::Fill(1)])
        .split(frame.area());

    let search_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(137, 180, 250)))
        .title("搜索栏")
        .padding(Padding::horizontal(2));
    let searchbar_inner = search_block.inner(main_layout[0]);
    let search_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Fill(1), Constraint::Max(8), Constraint::Max(8)])
        .flex(Flex::Center)
        .split(searchbar_inner);
    draw_searchbar(frame, app, &search_layout);
    frame.render_widget(search_block, main_layout[0]);

    let result_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(180, 190, 254)))
        .title("结果展示")
        .padding(Padding::horizontal(3));
    let result_inner = result_block.inner(main_layout[1]);
    frame.render_widget(result_block, main_layout[1]);
    draw_result(frame, app, &[result_inner]);
}

pub async fn call_tui(pool: &sqlx::SqlitePool) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut app = App::default();
    loop {
        terminal.draw(|f| draw_ui(f, &mut app))?;
        if let event::Event::Key(key) = event::read()? {
            process_event(&key, &mut app, pool).await;
        }
        if app.should_quit {
            break;
        }
    }
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}
