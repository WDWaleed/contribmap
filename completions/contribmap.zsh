#compdef contribmap

autoload -U is-at-least

_contribmap() {
    typeset -A opt_args
    typeset -a _arguments_options
    local ret=1

    if is-at-least 5.2; then
        _arguments_options=(-s -S -C)
    else
        _arguments_options=(-s -C)
    fi

    local context curcontext="$curcontext" state line
    _arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
'-V[Print version]' \
'--version[Print version]' \
":: :_contribmap_commands" \
"*::: :->contribmap" \
&& ret=0
    case $state in
    (contribmap)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:contribmap-command-$line[1]:"
        case $line[1] in
            (init)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(calendar)
_arguments "${_arguments_options[@]}" : \
'--day=[Explain this day in detail\: its count, level and repositories]:YYYY-MM-DD:_default' \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(github)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_contribmap__subcmd__github_commands" \
"*::: :->github" \
&& ret=0

    case $state in
    (github)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:contribmap-github-command-$line[1]:"
        case $line[1] in
            (verify)
_arguments "${_arguments_options[@]}" : \
'--out=[Write the report to this file as well as to stdout]:FILE:_files' \
'*--probe-day=[Also report this day'\''s calendar count and \`occurredAt\` values]:YYYY-MM-DD:_default' \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_contribmap__subcmd__github__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:contribmap-github-help-command-$line[1]:"
        case $line[1] in
            (verify)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(scan)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'--fetch[Run \`git fetch --all --prune\` in every clone first]' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(discover)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'--rediscover[Ignore the cached walk and read the disk again]' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(repos)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(plan)
_arguments "${_arguments_options[@]}" : \
'--date=[One day in full]:YYYY-MM-DD:_default' \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(day)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':date -- The day to show, as YYYY-MM-DD:_default' \
&& ret=0
;;
(text-days)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(distribution)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(reconcile)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(graph)
_arguments "${_arguments_options[@]}" : \
'--mode=[What the cells show]:MODE:((actual\:"What GitHub shows"
projected\:"The same, plus what the clones add"
plan\:"What the plan intends"
diff\:"Where the plan and the data disagree"))' \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'--compact[One character per day instead of two]' \
'--ascii[Digits instead of blocks, for terminals without colour]' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(export)
_arguments "${_arguments_options[@]}" : \
'--format=[The file format]:FORMAT:((json\:"The \`YearReport\` document"
csv\:"One row per day"))' \
'--out=[Write to this file instead of stdout]:FILE:_files' \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'--force[Overwrite \`--out\` if it already exists]' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(check)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'--strict[Fail on warnings as well as on critical findings]' \
'--require-fresh[Refuse a cached answer; refetch even inside the cache lifetime]' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(calibrate)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(cache)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
":: :_contribmap__subcmd__cache_commands" \
"*::: :->cache" \
&& ret=0

    case $state in
    (cache)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:contribmap-cache-command-$line[1]:"
        case $line[1] in
            (info)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(clear)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'--api[Clear the API cache]' \
'--scan[Clear the local scan cache]' \
'--discovery[Clear the cached discovery walk]' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_contribmap__subcmd__cache__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:contribmap-cache-help-command-$line[1]:"
        case $line[1] in
            (info)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(clear)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
;;
(serve)
_arguments "${_arguments_options[@]}" : \
'--port=[Port to bind; 0 picks a free one]:PORT:_default' \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'--open[Open a browser on start]' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(completions)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
':shell -- The shell to write the completion script for:(bash elvish fish powershell zsh)' \
&& ret=0
;;
(manpage)
_arguments "${_arguments_options[@]}" : \
'--config=[Configuration file to read instead of the default locations]:FILE:_files' \
'--year=[Plan year to report on]:YEAR:_default' \
'--source=[Which layers to use]:MODE:((both\:"GitHub and local clones"
github\:"GitHub only"
local\:"Local clones only; no network"))' \
'--target=[Contributions wanted on each text day; a count, not a level]:N:_default' \
'*--include=[Local-only terms to include in the projection]:TERMS:((unpushed\:"Unpushed commits on the default branch"
pending\:"Commits reachable only from other branches"
unreflected_future\:"Future-dated commits GitHub has not counted"))' \
'--model=[Level model used for projections]:MODEL:((active_day_quartiles\:"Quartiles of the year'\''s active days"
quarters_of_max\:"Fractions of the target. Legacy"))' \
'--today=[Treat this date as today]:YYYY-MM-DD:_default' \
'--jobs=[Repositories to scan in parallel]:N:_default' \
'(--no-merges)--merges[Count merge commits (the default)]' \
'(--merges)--no-merges[Leave merge commits out]' \
'--json[Machine-readable output on stdout]' \
'--no-color[Never emit ANSI colour, whatever the terminal supports]' \
'--no-cache[Ignore the caches for this run]' \
'--refresh[Refetch from GitHub even inside the cache lifetime]' \
'--allow-local-fallback[Fall back to local commits only when GitHub is unavailable]' \
'--redact[Hash repository names, paths, logins and subjects in every output]' \
'--verbose[Explain what the tool resolved and where it read it from]' \
'-h[Print help (see more with '\''--help'\'')]' \
'--help[Print help (see more with '\''--help'\'')]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_contribmap__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:contribmap-help-command-$line[1]:"
        case $line[1] in
            (init)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(calendar)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(github)
_arguments "${_arguments_options[@]}" : \
":: :_contribmap__subcmd__help__subcmd__github_commands" \
"*::: :->github" \
&& ret=0

    case $state in
    (github)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:contribmap-help-github-command-$line[1]:"
        case $line[1] in
            (verify)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(scan)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(discover)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(repos)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(status)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(plan)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(day)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(text-days)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(distribution)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(reconcile)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(graph)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(export)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(check)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(calibrate)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(cache)
_arguments "${_arguments_options[@]}" : \
":: :_contribmap__subcmd__help__subcmd__cache_commands" \
"*::: :->cache" \
&& ret=0

    case $state in
    (cache)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:contribmap-help-cache-command-$line[1]:"
        case $line[1] in
            (info)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(clear)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
(serve)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(completions)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(manpage)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
}

(( $+functions[_contribmap_commands] )) ||
_contribmap_commands() {
    local commands; commands=(
'init:Write a configuration file from the shipped example' \
'calendar:Print the contribution calendar as GitHub reports it' \
'github:Inspect GitHub access and the API surface' \
'scan:Scan the local clones' \
'discover:Find clones under the configured roots' \
'repos:List the repositories GitHub knows and whether they are cloned' \
'status:The at-a-glance summary' \
'plan:What every text day still needs, and what would overflow it' \
'day:One day in detail' \
'text-days:One row per text day' \
'distribution:Commit contributions per repository on text days' \
'reconcile:Compare local commits with the API'\''s per-repository counts' \
'graph:The year as a grid' \
'export:Write the report as JSON or CSV' \
'check:Fail when the plan is not being met' \
'calibrate:Report how well the level model reproduces GitHub'\''s levels' \
'cache:Inspect or clear the caches' \
'serve:Serve the local API and the embedded web interface' \
'completions:Print a shell completion script' \
'manpage:Print the manual page in roff format' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'contribmap commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__cache_commands] )) ||
_contribmap__subcmd__cache_commands() {
    local commands; commands=(
'info:Show what the caches hold and where they live' \
'clear:Remove cache entries' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'contribmap cache commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__cache__subcmd__clear_commands] )) ||
_contribmap__subcmd__cache__subcmd__clear_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap cache clear commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__cache__subcmd__help_commands] )) ||
_contribmap__subcmd__cache__subcmd__help_commands() {
    local commands; commands=(
'info:Show what the caches hold and where they live' \
'clear:Remove cache entries' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'contribmap cache help commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__cache__subcmd__help__subcmd__clear_commands] )) ||
_contribmap__subcmd__cache__subcmd__help__subcmd__clear_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap cache help clear commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__cache__subcmd__help__subcmd__help_commands] )) ||
_contribmap__subcmd__cache__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap cache help help commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__cache__subcmd__help__subcmd__info_commands] )) ||
_contribmap__subcmd__cache__subcmd__help__subcmd__info_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap cache help info commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__cache__subcmd__info_commands] )) ||
_contribmap__subcmd__cache__subcmd__info_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap cache info commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__calendar_commands] )) ||
_contribmap__subcmd__calendar_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap calendar commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__calibrate_commands] )) ||
_contribmap__subcmd__calibrate_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap calibrate commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__check_commands] )) ||
_contribmap__subcmd__check_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap check commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__completions_commands] )) ||
_contribmap__subcmd__completions_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap completions commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__day_commands] )) ||
_contribmap__subcmd__day_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap day commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__discover_commands] )) ||
_contribmap__subcmd__discover_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap discover commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__distribution_commands] )) ||
_contribmap__subcmd__distribution_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap distribution commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__export_commands] )) ||
_contribmap__subcmd__export_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap export commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__github_commands] )) ||
_contribmap__subcmd__github_commands() {
    local commands; commands=(
'verify:Run a fixed battery of read-only probes and print a Markdown report' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'contribmap github commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__github__subcmd__help_commands] )) ||
_contribmap__subcmd__github__subcmd__help_commands() {
    local commands; commands=(
'verify:Run a fixed battery of read-only probes and print a Markdown report' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'contribmap github help commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__github__subcmd__help__subcmd__help_commands] )) ||
_contribmap__subcmd__github__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap github help help commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__github__subcmd__help__subcmd__verify_commands] )) ||
_contribmap__subcmd__github__subcmd__help__subcmd__verify_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap github help verify commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__github__subcmd__verify_commands] )) ||
_contribmap__subcmd__github__subcmd__verify_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap github verify commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__graph_commands] )) ||
_contribmap__subcmd__graph_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap graph commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help_commands] )) ||
_contribmap__subcmd__help_commands() {
    local commands; commands=(
'init:Write a configuration file from the shipped example' \
'calendar:Print the contribution calendar as GitHub reports it' \
'github:Inspect GitHub access and the API surface' \
'scan:Scan the local clones' \
'discover:Find clones under the configured roots' \
'repos:List the repositories GitHub knows and whether they are cloned' \
'status:The at-a-glance summary' \
'plan:What every text day still needs, and what would overflow it' \
'day:One day in detail' \
'text-days:One row per text day' \
'distribution:Commit contributions per repository on text days' \
'reconcile:Compare local commits with the API'\''s per-repository counts' \
'graph:The year as a grid' \
'export:Write the report as JSON or CSV' \
'check:Fail when the plan is not being met' \
'calibrate:Report how well the level model reproduces GitHub'\''s levels' \
'cache:Inspect or clear the caches' \
'serve:Serve the local API and the embedded web interface' \
'completions:Print a shell completion script' \
'manpage:Print the manual page in roff format' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'contribmap help commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__cache_commands] )) ||
_contribmap__subcmd__help__subcmd__cache_commands() {
    local commands; commands=(
'info:Show what the caches hold and where they live' \
'clear:Remove cache entries' \
    )
    _describe -t commands 'contribmap help cache commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__cache__subcmd__clear_commands] )) ||
_contribmap__subcmd__help__subcmd__cache__subcmd__clear_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help cache clear commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__cache__subcmd__info_commands] )) ||
_contribmap__subcmd__help__subcmd__cache__subcmd__info_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help cache info commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__calendar_commands] )) ||
_contribmap__subcmd__help__subcmd__calendar_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help calendar commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__calibrate_commands] )) ||
_contribmap__subcmd__help__subcmd__calibrate_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help calibrate commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__check_commands] )) ||
_contribmap__subcmd__help__subcmd__check_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help check commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__completions_commands] )) ||
_contribmap__subcmd__help__subcmd__completions_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help completions commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__day_commands] )) ||
_contribmap__subcmd__help__subcmd__day_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help day commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__discover_commands] )) ||
_contribmap__subcmd__help__subcmd__discover_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help discover commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__distribution_commands] )) ||
_contribmap__subcmd__help__subcmd__distribution_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help distribution commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__export_commands] )) ||
_contribmap__subcmd__help__subcmd__export_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help export commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__github_commands] )) ||
_contribmap__subcmd__help__subcmd__github_commands() {
    local commands; commands=(
'verify:Run a fixed battery of read-only probes and print a Markdown report' \
    )
    _describe -t commands 'contribmap help github commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__github__subcmd__verify_commands] )) ||
_contribmap__subcmd__help__subcmd__github__subcmd__verify_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help github verify commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__graph_commands] )) ||
_contribmap__subcmd__help__subcmd__graph_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help graph commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__help_commands] )) ||
_contribmap__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help help commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__init_commands] )) ||
_contribmap__subcmd__help__subcmd__init_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help init commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__manpage_commands] )) ||
_contribmap__subcmd__help__subcmd__manpage_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help manpage commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__plan_commands] )) ||
_contribmap__subcmd__help__subcmd__plan_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help plan commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__reconcile_commands] )) ||
_contribmap__subcmd__help__subcmd__reconcile_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help reconcile commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__repos_commands] )) ||
_contribmap__subcmd__help__subcmd__repos_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help repos commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__scan_commands] )) ||
_contribmap__subcmd__help__subcmd__scan_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help scan commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__serve_commands] )) ||
_contribmap__subcmd__help__subcmd__serve_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help serve commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__status_commands] )) ||
_contribmap__subcmd__help__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help status commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__help__subcmd__text-days_commands] )) ||
_contribmap__subcmd__help__subcmd__text-days_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap help text-days commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__init_commands] )) ||
_contribmap__subcmd__init_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap init commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__manpage_commands] )) ||
_contribmap__subcmd__manpage_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap manpage commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__plan_commands] )) ||
_contribmap__subcmd__plan_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap plan commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__reconcile_commands] )) ||
_contribmap__subcmd__reconcile_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap reconcile commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__repos_commands] )) ||
_contribmap__subcmd__repos_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap repos commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__scan_commands] )) ||
_contribmap__subcmd__scan_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap scan commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__serve_commands] )) ||
_contribmap__subcmd__serve_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap serve commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__status_commands] )) ||
_contribmap__subcmd__status_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap status commands' commands "$@"
}
(( $+functions[_contribmap__subcmd__text-days_commands] )) ||
_contribmap__subcmd__text-days_commands() {
    local commands; commands=()
    _describe -t commands 'contribmap text-days commands' commands "$@"
}

if [ "$funcstack[1]" = "_contribmap" ]; then
    _contribmap "$@"
else
    compdef _contribmap contribmap
fi
