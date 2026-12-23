\set ON_ERROR_STOP on

SHOW shared_preload_libraries;
SHOW extension_control_path;
SHOW dynamic_library_path;

DO $$
BEGIN
    IF NOT EXISTS (SELECT FROM pg_available_extensions WHERE name = 'pg_snowid') THEN
        RAISE EXCEPTION 'pg_snowid.control not found through extension_control_path';
    END IF;
END
$$;

CREATE EXTENSION pg_snowid;

-- CREATE EXTENSION resolves module_pathname ('$libdir/pg_snowid') through
-- dynamic_library_path; calling the functions proves the symbols load.
DO $$
DECLARE
    installed text := (SELECT extversion FROM pg_extension WHERE extname = 'pg_snowid');
    available text := (SELECT default_version FROM pg_available_extensions WHERE name = 'pg_snowid');
    first_id bigint := snowid_generate(1);
    second_id bigint := snowid_generate(1);
BEGIN
    IF installed IS DISTINCT FROM available THEN
        RAISE EXCEPTION 'installed version % differs from default_version %', installed, available;
    END IF;
    IF first_id <= 0 OR second_id <= first_id THEN
        RAISE EXCEPTION 'IDs are not positive and increasing: %, %', first_id, second_id;
    END IF;
    IF cardinality(snowid_generate_batch(2, 100)) <> 100 THEN
        RAISE EXCEPTION 'snowid_generate_batch did not return 100 IDs';
    END IF;
END
$$;

-- ALTER EXTENSION ... UPDATE needs the upgrade scripts next to the control
-- file. Check that the previous release can reach the current one.
DO $$
DECLARE
    available text := (SELECT default_version FROM pg_available_extensions WHERE name = 'pg_snowid');
BEGIN
    IF NOT EXISTS (
        SELECT FROM pg_extension_update_paths('pg_snowid')
        WHERE target = available AND source <> available AND path IS NOT NULL
    ) THEN
        RAISE EXCEPTION 'no upgrade path to % found through extension_control_path', available;
    END IF;
END
$$;

ALTER EXTENSION pg_snowid UPDATE;

SELECT extversion AS pg_snowid_version FROM pg_extension WHERE extname = 'pg_snowid';
SELECT snowid_stats();
