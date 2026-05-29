-- TABLE github_events <-> SHARDS: 32 <-> COLLOCATION ID:1
SELECT create_distributed_table('github_events', 'repo_id');
SELECT truncate_local_data_after_distributing_table('github_events');
-- TABLE github_events_2 <-> SHARDS: 32 <-> COLLOCATION ID:1
SELECT create_distributed_table('github_events_2', 'repo_id');
SELECT truncate_local_data_after_distributing_table('github_events_2');
-- TABLE: states
SELECT create_reference_table(states);
-- TABLE "Test"."GithubEvents" <-> SHARDS: 32 <-> COLLOCATION ID:1
SELECT create_distributed_table('"Test"."GithubEvents"', 'repo_id');
SELECT truncate_local_data_after_distributing_table('"Test"."GithubEvents"');
