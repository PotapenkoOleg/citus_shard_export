create schema "Test";

CREATE TABLE "Test"."GithubEvents"

(
    event_id bigint,
    event_type text,
    event_public boolean,
    repo_id bigint,
    payload jsonb,
    repo jsonb,
    actor jsonb,
    org jsonb,
    created_at timestamp
);

SELECT create_distributed_table('"Test"."GithubEvents"', 'repo_id');

SELECT truncate_local_data_after_distributing_table('"Test"."GithubEvents"');

CREATE TABLE github_events
(
    event_id bigint,
    event_type text,
    event_public boolean,
    repo_id bigint,
    payload jsonb,
    repo jsonb,
    actor jsonb,
    org jsonb,
    created_at timestamp
);

SELECT create_distributed_table('github_events', 'repo_id');

SELECT truncate_local_data_after_distributing_table('public.github_events');

CREATE TABLE github_events_2
(
    event_id bigint,
    event_type text,
    event_public boolean,
    repo_id bigint,
    payload jsonb,
    repo jsonb,
    actor jsonb,
    org jsonb,
    created_at timestamp
);

SELECT create_distributed_table('github_events_2', 'repo_id');


CREATE TABLE states (
                        code char(2) PRIMARY KEY,
                        full_name text NOT NULL,
                        general_sales_tax numeric(4,3)
);

SELECT create_reference_table('states');


select table_name::varchar, citus_table_type, distribution_column, colocation_id, shard_count from citus_tables;

SHOW citus.shard_count;



