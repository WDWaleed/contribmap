# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_contribmap_global_optspecs
    string join \n config= year= source= target= include= merges no-merges model= json no-color no-cache refresh allow-local-fallback today= redact jobs= verbose h/help V/version
end

function __fish_contribmap_needs_command
    # Figure out if the current invocation already has a command.
    set -l cmd (commandline -opc)
    set -e cmd[1]
    argparse -s (__fish_contribmap_global_optspecs) -- $cmd 2>/dev/null
    or return
    if set -q argv[1]
        # Also print the command, so this can be used to figure out what it is.
        echo $argv[1]
        return 1
    end
    return 0
end

function __fish_contribmap_using_subcommand
    set -l cmd (__fish_contribmap_needs_command)
    test -z "$cmd"
    and return 1
    contains -- $cmd[1] $argv
end

complete -c contribmap -n "__fish_contribmap_needs_command" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_needs_command" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_needs_command" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_needs_command" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_needs_command" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_needs_command" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_needs_command" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_needs_command" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_needs_command" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_needs_command" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_needs_command" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_needs_command" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_needs_command" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_needs_command" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_needs_command" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_needs_command" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_needs_command" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_needs_command" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_needs_command" -s V -l version -d 'Print version'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "init" -d 'Write a configuration file from the shipped example'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "calendar" -d 'Print the contribution calendar as GitHub reports it'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "github" -d 'Inspect GitHub access and the API surface'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "scan" -d 'Scan the local clones'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "discover" -d 'Find clones under the configured roots'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "repos" -d 'List the repositories GitHub knows and whether they are cloned'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "status" -d 'The at-a-glance summary'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "plan" -d 'What every text day still needs, and what would overflow it'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "day" -d 'One day in detail'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "text-days" -d 'One row per text day'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "distribution" -d 'Commit contributions per repository on text days'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "reconcile" -d 'Compare local commits with the API\'s per-repository counts'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "graph" -d 'The year as a grid'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "export" -d 'Write the report as JSON or CSV'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "check" -d 'Fail when the plan is not being met'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "calibrate" -d 'Report how well the level model reproduces GitHub\'s levels'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "cache" -d 'Inspect or clear the caches'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "serve" -d 'Serve the local API and the embedded web interface'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "completions" -d 'Print a shell completion script'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "manpage" -d 'Print the manual page in roff format'
complete -c contribmap -n "__fish_contribmap_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand init" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l day -d 'Explain this day in detail: its count, level and repositories' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand calendar" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -f -a "verify" -d 'Run a fixed battery of read-only probes and print a Markdown report'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and not __fish_seen_subcommand_from verify help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l out -d 'Write the report to this file as well as to stdout' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l probe-day -d 'Also report this day\'s calendar count and `occurredAt` values' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from verify" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from help" -f -a "verify" -d 'Run a fixed battery of read-only probes and print a Markdown report'
complete -c contribmap -n "__fish_contribmap_using_subcommand github; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l fetch -d 'Run `git fetch --all --prune` in every clone first'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand scan" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l rediscover -d 'Ignore the cached walk and read the disk again'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand discover" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand repos" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand status" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l date -d 'One day in full' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand plan" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand day" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand text-days" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand distribution" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand reconcile" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l mode -d 'What the cells show' -r -f -a "actual\t'What GitHub shows'
projected\t'The same, plus what the clones add'
plan\t'What the plan intends'
diff\t'Where the plan and the data disagree'"
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l compact -d 'One character per day instead of two'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l ascii -d 'Digits instead of blocks, for terminals without colour'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand graph" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l format -d 'The file format' -r -f -a "json\t'The `YearReport` document'
csv\t'One row per day'"
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l out -d 'Write to this file instead of stdout' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l force -d 'Overwrite `--out` if it already exists'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand export" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l strict -d 'Fail on warnings as well as on critical findings'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l require-fresh -d 'Refuse a cached answer; refetch even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand check" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand calibrate" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -f -a "info" -d 'Show what the caches hold and where they live'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -f -a "clear" -d 'Remove cache entries'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and not __fish_seen_subcommand_from info clear help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from info" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l api -d 'Clear the API cache'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l scan -d 'Clear the local scan cache'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l discovery -d 'Clear the cached discovery walk'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from clear" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from help" -f -a "info" -d 'Show what the caches hold and where they live'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from help" -f -a "clear" -d 'Remove cache entries'
complete -c contribmap -n "__fish_contribmap_using_subcommand cache; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l port -d 'Port to bind; 0 picks a free one' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l open -d 'Open a browser on start'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand serve" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand completions" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l config -d 'Configuration file to read instead of the default locations' -r -F
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l year -d 'Plan year to report on' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l source -d 'Which layers to use' -r -f -a "both\t'GitHub and local clones'
github\t'GitHub only'
local\t'Local clones only; no network'"
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l target -d 'Contributions wanted on each text day; a count, not a level' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l include -d 'Local-only terms to include in the projection' -r -f -a "unpushed\t'Unpushed commits on the default branch'
pending\t'Commits reachable only from other branches'
unreflected_future\t'Future-dated commits GitHub has not counted'"
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l model -d 'Level model used for projections' -r -f -a "active_day_quartiles\t'Quartiles of the year\'s active days'
quarters_of_max\t'Fractions of the target. Legacy'"
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l today -d 'Treat this date as today' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l jobs -d 'Repositories to scan in parallel' -r
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l merges -d 'Count merge commits (the default)'
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l no-merges -d 'Leave merge commits out'
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l json -d 'Machine-readable output on stdout'
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l no-color -d 'Never emit ANSI colour, whatever the terminal supports'
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l no-cache -d 'Ignore the caches for this run'
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l refresh -d 'Refetch from GitHub even inside the cache lifetime'
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l allow-local-fallback -d 'Fall back to local commits only when GitHub is unavailable'
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l redact -d 'Hash repository names, paths, logins and subjects in every output'
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -l verbose -d 'Explain what the tool resolved and where it read it from'
complete -c contribmap -n "__fish_contribmap_using_subcommand manpage" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "init" -d 'Write a configuration file from the shipped example'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "calendar" -d 'Print the contribution calendar as GitHub reports it'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "github" -d 'Inspect GitHub access and the API surface'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "scan" -d 'Scan the local clones'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "discover" -d 'Find clones under the configured roots'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "repos" -d 'List the repositories GitHub knows and whether they are cloned'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "status" -d 'The at-a-glance summary'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "plan" -d 'What every text day still needs, and what would overflow it'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "day" -d 'One day in detail'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "text-days" -d 'One row per text day'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "distribution" -d 'Commit contributions per repository on text days'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "reconcile" -d 'Compare local commits with the API\'s per-repository counts'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "graph" -d 'The year as a grid'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "export" -d 'Write the report as JSON or CSV'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "check" -d 'Fail when the plan is not being met'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "calibrate" -d 'Report how well the level model reproduces GitHub\'s levels'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "cache" -d 'Inspect or clear the caches'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "serve" -d 'Serve the local API and the embedded web interface'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "completions" -d 'Print a shell completion script'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "manpage" -d 'Print the manual page in roff format'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and not __fish_seen_subcommand_from init calendar github scan discover repos status plan day text-days distribution reconcile graph export check calibrate cache serve completions manpage help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and __fish_seen_subcommand_from github" -f -a "verify" -d 'Run a fixed battery of read-only probes and print a Markdown report'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and __fish_seen_subcommand_from cache" -f -a "info" -d 'Show what the caches hold and where they live'
complete -c contribmap -n "__fish_contribmap_using_subcommand help; and __fish_seen_subcommand_from cache" -f -a "clear" -d 'Remove cache entries'
