use sqlx::FromRow;
#[derive(Debug, Clone, FromRow)]
pub struct CliTeacherInfo {
    pub name: String,
    pub avg_pro: Option<f64>,
    pub avg_exp: Option<f64>,
    pub avg_frd: Option<f64>,
    pub avg_total: Option<f64>,
}

#[derive(Debug, Clone, FromRow)]
pub struct TeacherInfo {
    pub name: String,
    pub dept: String,
    pub avg_pro: Option<f64>,
    pub avg_exp: Option<f64>,
    pub avg_frd: Option<f64>,
    pub avg_total: Option<f64>,
    pub courses: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct Review {
    pub user_name: String,
    pub comment: String,
    pub time: String,
    pub tags: String,
    pub up_vote: Option<i64>,
    pub down_vote: Option<i64>,
    pub pro: Option<i64>,
    pub exp: Option<i64>,
    pub frd: Option<i64>,
    pub total: Option<i64>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Focus {
    Searchbar,
    SortBy,
    Order,
    TeacherArea,
    CriticArea,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SearchState {
    SearchTeacher,
    SearchCourse,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SearchResult {
    TeacherResult,
    CriticResult,
}

#[derive(Debug, Clone)]
pub struct App {
    pub teacher_name: String,
    pub course_name: String,
    pub teacher_result: Vec<TeacherInfo>,
    pub teacher_offset: usize,
    pub teacher_select: usize,
    pub visible_teacher_count: usize,
    pub visible_critic_count: usize,
    pub critic_result: Vec<Review>,
    pub critic_offset: usize,
    pub sortby_content: Vec<&'static str>,
    pub sortby_idx: usize,
    pub order_content: Vec<&'static str>,
    pub order_idx: usize,
    pub focus: Focus,
    pub result_page: SearchResult,
    pub search_state: SearchState,
    pub should_quit: bool,
}

impl Default for App {
    fn default() -> Self {
        App {
            teacher_name: String::new(),
            course_name: String::new(),
            teacher_result: Vec::new(),
            teacher_offset: 0,
            teacher_select: 0,
            visible_teacher_count: 0,
            visible_critic_count: 0,
            critic_result: Vec::new(),
            critic_offset: 0,
            sortby_content: vec!["总分", "专业", "表达", "友好"],
            sortby_idx: 0,
            order_content: vec!["降序", "升序"],
            order_idx: 0,
            focus: Focus::Searchbar,
            result_page: SearchResult::TeacherResult,
            search_state: SearchState::SearchTeacher,
            should_quit: false,
        }
    }
}
