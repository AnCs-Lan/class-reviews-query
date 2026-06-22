use clap::Parser;
use sqlx::{FromRow, QueryBuilder, Sqlite};
use std::str::FromStr;

#[derive(Parser)]
struct Args {
    model: Option<char>,
    name: Option<String>,
    #[arg(short, long, default_value = "5")]
    length: usize,
    #[arg(short, long, default_value = "d")]
    order: String,
}

#[derive(FromRow)]
struct Review {
    comment: String,
    up_vote: Option<i64>,
    down_vote: Option<i64>,
    rate_professionalism: Option<i64>,
    rate_expressive: Option<i64>,
    rate_friendliness: Option<i64>,
    rate_total: Option<i64>,
}

struct TeacherComments {
    reviews: Vec<Review>,
    avg_pro: f64,
    avg_exp: f64,
    avg_frd: f64,
    avg_total: f64,
}

#[derive(FromRow)]
struct Teacher {
    name: String,
    avg_pro: Option<f64>,
    avg_exp: Option<f64>,
    avg_frd: Option<f64>,
    avg_total: Option<f64>,
}

async fn get_teacher_review(
    name: String,
    pool: &sqlx::SqlitePool,
    ord: &str,
) -> Result<Option<TeacherComments>, Box<dyn std::error::Error>> {
    let mut builder = QueryBuilder::<Sqlite>::new(
        r#"
        SELECT 
            r.comment AS comment,
            r.up_vote AS up_vote,
            r.down_vote AS down_vote,
            r.rate_professinalism AS rate_professionalism,
            r.rate_expressive AS rate_expressive,
            r.rate_friendliness AS rate_friendliness,
            r.rate_total AS rate_total
        FROM reviews r
        INNER JOIN teachers t ON r.teacher_id = t.id
        WHERE t.name = "#,
    );
    builder.push_bind(&name);
    builder.push(" ORDER BY ");
    match ord {
        "u" => builder.push("rate_total ASC"),
        _ => builder.push("rate_total DESC"),
    };

    let flat_row = builder.build_query_as::<Review>().fetch_all(pool).await?;

    if flat_row.is_empty() {
        return Ok(None);
    }

    let count = flat_row.len() as f64;
    let sum_pro = flat_row
        .iter()
        .map(|r| r.rate_professionalism.unwrap_or(0))
        .sum::<i64>();
    let sum_exp = flat_row
        .iter()
        .map(|r| r.rate_expressive.unwrap_or(0))
        .sum::<i64>();
    let sum_frd = flat_row
        .iter()
        .map(|r| r.rate_friendliness.unwrap_or(0))
        .sum::<i64>();
    let sum_total = flat_row
        .iter()
        .map(|r| r.rate_total.unwrap_or(0))
        .sum::<i64>();

    let teacher_comments = TeacherComments {
        reviews: flat_row,
        avg_pro: (sum_pro as f64 / count),
        avg_exp: (sum_exp as f64 / count),
        avg_frd: (sum_frd as f64 / count),
        avg_total: (sum_total as f64 / count),
    };

    Ok(Some(teacher_comments))
}

async fn get_course_table(
    course: String,
    pool: &sqlx::SqlitePool,
    ord: &str,
) -> Result<Option<Vec<Teacher>>, Box<dyn std::error::Error>> {
    let mut builder = QueryBuilder::<Sqlite>::new(
        r#"
        SELECT 
            t.name AS name,
            ROUND(AVG(r.rate_total),2) AS avg_total,
            ROUND(AVG(r.rate_professinalism),2) AS avg_pro,
            ROUND(AVG(r.rate_expressive),2) AS avg_exp,
            ROUND(AVG(r.rate_friendliness),2) AS avg_frd
        FROM teachers t
        INNER JOIN reviews r ON r.teacher_id = t.id
        WHERE t.id IN (
                SELECT r_inner.teacher_id
                FROM reviews r_inner 
                INNER JOIN courses c ON c.id = r_inner.course_id
                WHERE c.name = "#,
    );
    builder.push_bind(&course);
    builder.push(" ) GROUP BY t.id, t.name");
    builder.push(" ORDER BY ");
    match ord {
        "u" => builder.push("avg_total ASC"),
        _ => builder.push("avg_total DESC"),
    };

    let flat_row = builder.build_query_as::<Teacher>().fetch_all(pool).await?;
    if flat_row.is_empty() {
        return Ok(None);
    }

    Ok(Some(flat_row))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("未找到DATABASE_URL,请检查目录");
    let connect_option =
        sqlx::sqlite::SqliteConnectOptions::from_str(&database_url)?.create_if_missing(true);
    let pool = sqlx::SqlitePool::connect_with(connect_option).await?;

    let ord = match args.order.as_str() {
        "u" => "评分升序",
        _ => "评分降序",
    };

    match args.model {
        Some('t') => {
            match get_teacher_review(args.name.clone().unwrap(), &pool, args.order.as_str()).await {
                Ok(Some(comments)) => {
                    println!(
                        "教师 {} 的均分为 {:.2} ,其中专业性 {:.2} 分，表达 {:.2} 分, 友好度 {:.2} 分",
                        args.name.unwrap(),
                        comments.avg_total,
                        comments.avg_pro,
                        comments.avg_exp,
                        comments.avg_frd
                    );
                    println!("接下来为{}的最多前{}条详细评价:\n", ord, args.length);
                    let mut count = 0;
                    for item in comments.reviews.iter().take(args.length) {
                        count += 1;
                        println!(
                            "{}: 专业性: {}  表达: {}  友好度: {}",
                            count,
                            item.rate_professionalism.unwrap_or(0),
                            item.rate_expressive.unwrap_or(0),
                            item.rate_friendliness.unwrap_or(0)
                        );
                        println!("评论 : {}", item.comment);
                        println!(
                            "赞 : {}    踩 : {}\n",
                            item.up_vote.unwrap_or(0),
                            item.down_vote.unwrap_or(0)
                        );
                    }
                }
                Ok(None) => {
                    println!("不存在该教师的数据，请检查姓名是否正确，或该老师未曾获得评价");
                }
                Err(e) => {
                    println!("数据库出错：{}", e);
                }
            }
        }
        Some('c') => {
            match get_course_table(args.name.clone().unwrap(), &pool, args.order.as_str()).await {
                Ok(Some(teachers)) => {
                    println!(
                        "课程{}的相关教师{}排列的最多{}名查询结果如下:\n",
                        args.name.clone().unwrap(),
                        ord,
                        args.length
                    );
                    let mut count = 0;
                    for item in teachers.iter().take(args.length) {
                        count += 1;
                        println!(
                            "{}: 姓名: {}       均分为 {} ,其中专业性 {} 分，表达 {} 分, 友好度 {} 分\n",
                            count,
                            item.name,
                            item.avg_total.unwrap_or(0.0),
                            item.avg_pro.unwrap_or(0.0),
                            item.avg_exp.unwrap_or(0.0),
                            item.avg_frd.unwrap_or(0.0)
                        );
                    }
                }
                Ok(None) => {
                    println!(
                        "未查询到教师，请检查课程名称是否与活水一致（因为目前还没做模糊匹配）"
                    );
                }
                Err(e) => {
                    println!("数据库出错: {}", e);
                }
            }
        }
        Some(_) => println!("无效参数，请输入t或c"),
        None => println!("没有输入模式参数，这里本来该转TUI模式，但是还没写……"),
    }
    Ok(())
}
