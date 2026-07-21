use crate::types::{App, Review, TeacherInfo};
use sqlx::{QueryBuilder, Sqlite, SqlitePool};

pub async fn search_teacher(app: &mut App, pool: &SqlitePool) {
    let sort_by = match app.sortby_idx {
        0 => "avg_total",
        1 => "avg_pro",
        2 => "avg_exp",
        3 => "avg_frd",
        _ => "avg_total",
    };
    let order = match app.order_idx {
        0 => " DESC",
        1 => " ASC",
        _ => " DESC",
    };
    let mut builder = QueryBuilder::<Sqlite>::new(
        r#"
        SELECT
            t.name AS name,
            t.dept AS dept,
            ROUND(AVG(r.pro),2) AS avg_pro,
            ROUND(AVG(r.exp),2) AS avg_exp,
            ROUND(AVG(r.frd),2) AS avg_frd,
            Round(AVG(r.total),2) AS avg_total,
            GROUP_CONCAT(DISTINCT c.name) AS courses
        FROM
            teacher t
            JOIN review r ON t.id = r.teacher_id
            JOIN course c ON r.course_id = c.id
        WHERE
            ( 
        "#,
    );
    builder
        .push_bind(&app.teacher_name)
        .push(r#" != '' OR "#)
        .push_bind(&app.course_name)
        .push(r#" != '') AND ( t.name = "#)
        .push_bind(&app.teacher_name)
        .push("OR ")
        .push_bind(&app.teacher_name)
        .push(r#" = '')"#)
        .push(
            r#"
        AND (
            EXISTS (
                SELECT 1
                FROM review r2
                JOIN course c2 ON r2.course_id = c2.id
                WHERE r2.teacher_id = t.id
                  AND c2.name = 
        "#,
        )
        .push_bind(&app.course_name)
        .push(") OR ")
        .push_bind(&app.course_name)
        .push(
            r#"
                    = ''
            )    
        GROUP BY
            t.name, t.dept
        ORDER BY
        "#,
        )
        .push(sort_by)
        .push(order);

    app.teacher_result = builder
        .build_query_as::<TeacherInfo>()
        .fetch_all(pool)
        .await
        .expect("数据库查询教师数据失败")
}

pub async fn search_critic(app: &mut App, pool: &SqlitePool) {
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
        FROM 
            review r
            JOIN teacher t ON r.teacher_id = t.id
        WHERE
            t.name = 
        "#,
    );
    builder
        .push_bind(&app.teacher_result[app.teacher_select].name)
        .push(
            r#"
            ORDER BY
            r.time DESC
        "#,
        );
    app.critic_result = builder
        .build_query_as::<Review>()
        .fetch_all(pool)
        .await
        .expect("获取评论失败");
}
