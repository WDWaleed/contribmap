
using namespace System.Management.Automation
using namespace System.Management.Automation.Language

Register-ArgumentCompleter -Native -CommandName 'contribmap' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $commandElements = $commandAst.CommandElements
    $command = @(
        'contribmap'
        for ($i = 1; $i -lt $commandElements.Count; $i++) {
            $element = $commandElements[$i]
            if ($element -isnot [StringConstantExpressionAst] -or
                $element.StringConstantType -ne [StringConstantType]::BareWord -or
                $element.Value.StartsWith('-') -or
                $element.Value -eq $wordToComplete) {
                break
        }
        $element.Value
    }) -join ';'

    $completions = @(switch ($command) {
        'contribmap' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('init', 'init', [CompletionResultType]::ParameterValue, 'Write a configuration file from the shipped example')
            [CompletionResult]::new('calendar', 'calendar', [CompletionResultType]::ParameterValue, 'Print the contribution calendar as GitHub reports it')
            [CompletionResult]::new('github', 'github', [CompletionResultType]::ParameterValue, 'Inspect GitHub access and the API surface')
            [CompletionResult]::new('scan', 'scan', [CompletionResultType]::ParameterValue, 'Scan the local clones')
            [CompletionResult]::new('discover', 'discover', [CompletionResultType]::ParameterValue, 'Find clones under the configured roots')
            [CompletionResult]::new('repos', 'repos', [CompletionResultType]::ParameterValue, 'List the repositories GitHub knows and whether they are cloned')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'The at-a-glance summary')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'What every text day still needs, and what would overflow it')
            [CompletionResult]::new('day', 'day', [CompletionResultType]::ParameterValue, 'One day in detail')
            [CompletionResult]::new('text-days', 'text-days', [CompletionResultType]::ParameterValue, 'One row per text day')
            [CompletionResult]::new('distribution', 'distribution', [CompletionResultType]::ParameterValue, 'Commit contributions per repository on text days')
            [CompletionResult]::new('reconcile', 'reconcile', [CompletionResultType]::ParameterValue, 'Compare local commits with the API''s per-repository counts')
            [CompletionResult]::new('graph', 'graph', [CompletionResultType]::ParameterValue, 'The year as a grid')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Write the report as JSON or CSV')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Fail when the plan is not being met')
            [CompletionResult]::new('calibrate', 'calibrate', [CompletionResultType]::ParameterValue, 'Report how well the level model reproduces GitHub''s levels')
            [CompletionResult]::new('cache', 'cache', [CompletionResultType]::ParameterValue, 'Inspect or clear the caches')
            [CompletionResult]::new('serve', 'serve', [CompletionResultType]::ParameterValue, 'Serve the local API and the embedded web interface')
            [CompletionResult]::new('completions', 'completions', [CompletionResultType]::ParameterValue, 'Print a shell completion script')
            [CompletionResult]::new('manpage', 'manpage', [CompletionResultType]::ParameterValue, 'Print the manual page in roff format')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'contribmap;init' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;calendar' {
            [CompletionResult]::new('--day', '--day', [CompletionResultType]::ParameterName, 'Explain this day in detail: its count, level and repositories')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;github' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('verify', 'verify', [CompletionResultType]::ParameterValue, 'Run a fixed battery of read-only probes and print a Markdown report')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'contribmap;github;verify' {
            [CompletionResult]::new('--out', '--out', [CompletionResultType]::ParameterName, 'Write the report to this file as well as to stdout')
            [CompletionResult]::new('--probe-day', '--probe-day', [CompletionResultType]::ParameterName, 'Also report this day''s calendar count and `occurredAt` values')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;github;help' {
            [CompletionResult]::new('verify', 'verify', [CompletionResultType]::ParameterValue, 'Run a fixed battery of read-only probes and print a Markdown report')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'contribmap;github;help;verify' {
            break
        }
        'contribmap;github;help;help' {
            break
        }
        'contribmap;scan' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--fetch', '--fetch', [CompletionResultType]::ParameterName, 'Run `git fetch --all --prune` in every clone first')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;discover' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--rediscover', '--rediscover', [CompletionResultType]::ParameterName, 'Ignore the cached walk and read the disk again')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;repos' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;status' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;plan' {
            [CompletionResult]::new('--date', '--date', [CompletionResultType]::ParameterName, 'One day in full')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;day' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;text-days' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;distribution' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;reconcile' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;graph' {
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'What the cells show')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--compact', '--compact', [CompletionResultType]::ParameterName, 'One character per day instead of two')
            [CompletionResult]::new('--ascii', '--ascii', [CompletionResultType]::ParameterName, 'Digits instead of blocks, for terminals without colour')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;export' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'The file format')
            [CompletionResult]::new('--out', '--out', [CompletionResultType]::ParameterName, 'Write to this file instead of stdout')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Overwrite `--out` if it already exists')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;check' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--strict', '--strict', [CompletionResultType]::ParameterName, 'Fail on warnings as well as on critical findings')
            [CompletionResult]::new('--require-fresh', '--require-fresh', [CompletionResultType]::ParameterName, 'Refuse a cached answer; refetch even inside the cache lifetime')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;calibrate' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;cache' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Show what the caches hold and where they live')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Remove cache entries')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'contribmap;cache;info' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;cache;clear' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--api', '--api', [CompletionResultType]::ParameterName, 'Clear the API cache')
            [CompletionResult]::new('--scan', '--scan', [CompletionResultType]::ParameterName, 'Clear the local scan cache')
            [CompletionResult]::new('--discovery', '--discovery', [CompletionResultType]::ParameterName, 'Clear the cached discovery walk')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;cache;help' {
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Show what the caches hold and where they live')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Remove cache entries')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'contribmap;cache;help;info' {
            break
        }
        'contribmap;cache;help;clear' {
            break
        }
        'contribmap;cache;help;help' {
            break
        }
        'contribmap;serve' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Port to bind; 0 picks a free one')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--open', '--open', [CompletionResultType]::ParameterName, 'Open a browser on start')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;completions' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;manpage' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Configuration file to read instead of the default locations')
            [CompletionResult]::new('--year', '--year', [CompletionResultType]::ParameterName, 'Plan year to report on')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Which layers to use')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Contributions wanted on each text day; a count, not a level')
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'Local-only terms to include in the projection')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Level model used for projections')
            [CompletionResult]::new('--today', '--today', [CompletionResultType]::ParameterName, 'Treat this date as today')
            [CompletionResult]::new('--jobs', '--jobs', [CompletionResultType]::ParameterName, 'Repositories to scan in parallel')
            [CompletionResult]::new('--merges', '--merges', [CompletionResultType]::ParameterName, 'Count merge commits (the default)')
            [CompletionResult]::new('--no-merges', '--no-merges', [CompletionResultType]::ParameterName, 'Leave merge commits out')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Machine-readable output on stdout')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Never emit ANSI colour, whatever the terminal supports')
            [CompletionResult]::new('--no-cache', '--no-cache', [CompletionResultType]::ParameterName, 'Ignore the caches for this run')
            [CompletionResult]::new('--refresh', '--refresh', [CompletionResultType]::ParameterName, 'Refetch from GitHub even inside the cache lifetime')
            [CompletionResult]::new('--allow-local-fallback', '--allow-local-fallback', [CompletionResultType]::ParameterName, 'Fall back to local commits only when GitHub is unavailable')
            [CompletionResult]::new('--redact', '--redact', [CompletionResultType]::ParameterName, 'Hash repository names, paths, logins and subjects in every output')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Explain what the tool resolved and where it read it from')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'contribmap;help' {
            [CompletionResult]::new('init', 'init', [CompletionResultType]::ParameterValue, 'Write a configuration file from the shipped example')
            [CompletionResult]::new('calendar', 'calendar', [CompletionResultType]::ParameterValue, 'Print the contribution calendar as GitHub reports it')
            [CompletionResult]::new('github', 'github', [CompletionResultType]::ParameterValue, 'Inspect GitHub access and the API surface')
            [CompletionResult]::new('scan', 'scan', [CompletionResultType]::ParameterValue, 'Scan the local clones')
            [CompletionResult]::new('discover', 'discover', [CompletionResultType]::ParameterValue, 'Find clones under the configured roots')
            [CompletionResult]::new('repos', 'repos', [CompletionResultType]::ParameterValue, 'List the repositories GitHub knows and whether they are cloned')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'The at-a-glance summary')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'What every text day still needs, and what would overflow it')
            [CompletionResult]::new('day', 'day', [CompletionResultType]::ParameterValue, 'One day in detail')
            [CompletionResult]::new('text-days', 'text-days', [CompletionResultType]::ParameterValue, 'One row per text day')
            [CompletionResult]::new('distribution', 'distribution', [CompletionResultType]::ParameterValue, 'Commit contributions per repository on text days')
            [CompletionResult]::new('reconcile', 'reconcile', [CompletionResultType]::ParameterValue, 'Compare local commits with the API''s per-repository counts')
            [CompletionResult]::new('graph', 'graph', [CompletionResultType]::ParameterValue, 'The year as a grid')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Write the report as JSON or CSV')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Fail when the plan is not being met')
            [CompletionResult]::new('calibrate', 'calibrate', [CompletionResultType]::ParameterValue, 'Report how well the level model reproduces GitHub''s levels')
            [CompletionResult]::new('cache', 'cache', [CompletionResultType]::ParameterValue, 'Inspect or clear the caches')
            [CompletionResult]::new('serve', 'serve', [CompletionResultType]::ParameterValue, 'Serve the local API and the embedded web interface')
            [CompletionResult]::new('completions', 'completions', [CompletionResultType]::ParameterValue, 'Print a shell completion script')
            [CompletionResult]::new('manpage', 'manpage', [CompletionResultType]::ParameterValue, 'Print the manual page in roff format')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'contribmap;help;init' {
            break
        }
        'contribmap;help;calendar' {
            break
        }
        'contribmap;help;github' {
            [CompletionResult]::new('verify', 'verify', [CompletionResultType]::ParameterValue, 'Run a fixed battery of read-only probes and print a Markdown report')
            break
        }
        'contribmap;help;github;verify' {
            break
        }
        'contribmap;help;scan' {
            break
        }
        'contribmap;help;discover' {
            break
        }
        'contribmap;help;repos' {
            break
        }
        'contribmap;help;status' {
            break
        }
        'contribmap;help;plan' {
            break
        }
        'contribmap;help;day' {
            break
        }
        'contribmap;help;text-days' {
            break
        }
        'contribmap;help;distribution' {
            break
        }
        'contribmap;help;reconcile' {
            break
        }
        'contribmap;help;graph' {
            break
        }
        'contribmap;help;export' {
            break
        }
        'contribmap;help;check' {
            break
        }
        'contribmap;help;calibrate' {
            break
        }
        'contribmap;help;cache' {
            [CompletionResult]::new('info', 'info', [CompletionResultType]::ParameterValue, 'Show what the caches hold and where they live')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Remove cache entries')
            break
        }
        'contribmap;help;cache;info' {
            break
        }
        'contribmap;help;cache;clear' {
            break
        }
        'contribmap;help;serve' {
            break
        }
        'contribmap;help;completions' {
            break
        }
        'contribmap;help;manpage' {
            break
        }
        'contribmap;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
