use crate::types::{CliTeacherInfo, Review};
use clap::Parser;
use sqlx::{QueryBuilder, Sqlite};

#[derive(Parser, Clone)]
pub struct Cli {
    pub model: Option<String>,
    name: Option<String>,
    #[arg(short, long, default_value = "5")]
    length: usize,
    #[arg(short, long, default_value = "d")]
    order: String,
}

struct TeacherComments {
    reviews: Vec<Review>,
    avg_pro: f64,
    avg_exp: f64,
    avg_frd: f64,
    avg_total: f64,
}

async fn get_teacher_review(
    args: Cli,
    pool: &sqlx::SqlitePool,
) -> Result<Option<TeacherComments>, Box<dyn std::error::Error>> {
    let mut builder = QueryBuilder::<Sqlite>::new(
        r#"
        SELECT 
            r.user_name AS user_name,
            r.comment AS comment,
            r.time AS time,
            r.tags AS tags,
            r.up_vote AS up_vote,
            r.down_vote AS down_vote,
            r.pro AS pro,
            r.exp AS exp,
            r.frd AS frd,
            r.total AS total
        FROM review r
        INNER JOIN teacher t ON r.teacher_id = t.id
        WHERE t.name = "#,
    );
    builder.push_bind(&args.name);
    builder.push(" ORDER BY ");
    match args.order.as_str() {
        "u" => builder.push("total ASC"),
        _ => builder.push("total DESC"),
    };

    let flat_row = builder.build_query_as::<Review>().fetch_all(pool).await?;

    if flat_row.is_empty() {
        return Ok(None);
    }

    let count = flat_row.len() as f64;
    let sum_pro = flat_row.iter().map(|r| r.pro.unwrap_or(0)).sum::<i64>();
    let sum_exp = flat_row.iter().map(|r| r.exp.unwrap_or(0)).sum::<i64>();
    let sum_frd = flat_row.iter().map(|r| r.frd.unwrap_or(0)).sum::<i64>();
    let sum_total = flat_row.iter().map(|r| r.total.unwrap_or(0)).sum::<i64>();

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
    args: Cli,
    pool: &sqlx::SqlitePool,
) -> Result<Option<Vec<CliTeacherInfo>>, Box<dyn std::error::Error>> {
    let mut builder = QueryBuilder::<Sqlite>::new(
        r#"
        SELECT 
            t.name AS name,
            ROUND(AVG(r.total),2) AS avg_total,
            ROUND(AVG(r.pro),2) AS avg_pro,
            ROUND(AVG(r.exp),2) AS avg_exp,
            ROUND(AVG(r.frd),2) AS avg_frd
        FROM teacher t
        INNER JOIN review r ON r.teacher_id = t.id
        WHERE t.id IN (
                SELECT r_inner.teacher_id
                FROM review r_inner 
                INNER JOIN course c ON c.id = r_inner.course_id
                WHERE c.name = "#,
    );
    builder.push_bind(&args.name);
    builder.push(" ) GROUP BY t.id, t.name");
    builder.push(" ORDER BY ");
    match args.order.as_str() {
        "u" => builder.push("avg_total ASC"),
        _ => builder.push("avg_total DESC"),
    };

    let flat_row = builder
        .build_query_as::<CliTeacherInfo>()
        .fetch_all(pool)
        .await?;
    if flat_row.is_empty() {
        return Ok(None);
    }

    Ok(Some(flat_row))
}

async fn query_teacher_mode(args: Cli, pool: sqlx::SqlitePool) {
    let ord = match args.order.as_str() {
        "u" => "评分升序",
        _ => "评分降序",
    };
    match get_teacher_review(args.clone(), &pool).await {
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
                    item.pro.unwrap_or(0),
                    item.exp.unwrap_or(0),
                    item.frd.unwrap_or(0)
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

async fn query_course_mode(args: Cli, pool: sqlx::SqlitePool) {
    let ord = match args.order.as_str() {
        "u" => "评分升序",
        _ => "评分降序",
    };

    match get_course_table(args.clone(), &pool).await {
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
            println!("未查询到教师，请检查课程名称是否与活水一致（因为目前还没做模糊匹配）");
        }
        Err(e) => {
            println!("数据库出错: {}", e);
        }
    }
}

pub async fn use_cli(args: Cli, pool: sqlx::SqlitePool) {
    match args.model.clone().unwrap().as_str() {
        "t" => query_teacher_mode(args, pool).await,
        "c" => query_course_mode(args, pool).await,
        _ => println!("无效参数，请输入t或c"),
    }
}
