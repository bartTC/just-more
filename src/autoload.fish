# Complete menu commands in the current project.
#
# Cache rows across requests while the Justfile dump stays unchanged. A row
# with an empty suggestion ends completion at a known leaf. Unknown prefixes
# and words beginning with a dash go to just's native completer.
function __just_more
    set -l words (commandline -opc)
    if not string match -q -- '-*' (commandline -ct)
        set -l dump (command just --no-dotenv --dump --dump-format json 2>/dev/null | string collect)
        if test -n "$dump"
            if not set -q __just_more_dump; or test "$dump" != "$__just_more_dump"
                set -g __just_more_dump "$dump"
                set -g __just_more_rows (printf '%s\n' "$dump" | command @READ_MENU@ 2>/dev/null)
            end
            set -l prefix (string join ' ' -- $words[2..-1])
            set -l key (string escape --style=regex -- "$prefix")
            printf '%s\n' $__just_more_rows | string replace -rf "^$key"'\t' ''
            and return
        end
    end
    JUST_COMPLETE=fish command just -- $words (commandline -ct)
end
complete -k -x -c just -a '(__just_more)'
