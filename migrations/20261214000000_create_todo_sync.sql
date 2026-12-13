-- Todo 云同步：用户级 JSONB 状态 + 附件二进制
-- 不修改现有 todos 表；同步状态独立存储，便于快速上线。
-- 执行前请确认连接的是开发库。

create table if not exists todo_sync_state (
    user_id uuid primary key references users(id) on delete cascade,
    state jsonb not null default '{"tasks":[],"lists":[],"tags":[]}'::jsonb,
    version bigint not null default 0,
    updated_at timestamptz not null default now()
);

comment on table todo_sync_state is 'Todo 用户级云同步快照：tasks/lists/tags 按 updatedAt 合并';
comment on column todo_sync_state.version is '每次成功合并后 +1，供客户端判断是否有更新';

create table if not exists todo_attachment_blobs (
    id uuid primary key,
    user_id uuid not null references users(id) on delete cascade,
    file_name varchar(255) not null,
    mime_type varchar(120) not null,
    size_bytes integer not null,
    data bytea not null,
    created_at timestamptz not null default now(),
    constraint todo_attachment_size check (size_bytes >= 0 and size_bytes <= 26214400)
);

comment on table todo_attachment_blobs is 'Todo 附件二进制；单文件最大 25MB';

create index if not exists idx_todo_attachment_blobs_user
    on todo_attachment_blobs (user_id);
