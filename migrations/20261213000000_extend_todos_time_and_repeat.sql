-- 扩展 todos：开始/结束时间与完整重复规则
-- ⚠️ 该迁移尚未执行。等确认开发库（rust_blog_dev）后再运行。
-- 原有 reminder_enabled / reminder_period / reminder_count /
-- reminder_window_start / reminder_window_end 继续用于随机提醒配置。

alter table todos add column if not exists start_date date;
alter table todos add column if not exists start_time time;
alter table todos add column if not exists due_time time;
alter table todos add column if not exists repeat_rule jsonb;

comment on column todos.start_date is '任务开始日期';
comment on column todos.start_time is '任务开始时间；为空表示全天';
comment on column todos.due_time is '任务结束/截止时间；为空表示全天';
comment on column todos.repeat_rule is '完整重复规则 JSON（daily/weekly/monthly 等）';

create index if not exists idx_todos_user_start
    on todos (user_id, start_date)
    where deleted_at is null;

create index if not exists idx_todos_user_due_time
    on todos (user_id, due_date, due_time)
    where deleted_at is null;
