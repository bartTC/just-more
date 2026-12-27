# Complete commands from the project where this snapshot was generated.
#
# Check the nearest Justfile so a nested project can use its own completions.
# A matching case returns even at a leaf to suppress unrelated suggestions.
function __just_more
    set -l words (commandline -opc)
    set -l dir "$PWD"
    while test "$dir" != /; and not test -f "$dir/Justfile"; and not test -f "$dir/justfile"; and not test -f "$dir/.justfile"
        set dir (path dirname "$dir")
    end
    if test "$dir" -ef @ROOT@; and not string match -q -- '-*' (commandline -ct)
        set -l prefix (string join ' ' -- $words[2..-1])
        switch "$prefix"
@CASES@
        end
    end
    JUST_COMPLETE=fish just -- $words (commandline -ct)
end
complete -e -c just
complete -k -x -c just -a '(__just_more)'
