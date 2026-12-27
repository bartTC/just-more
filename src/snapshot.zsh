# Complete commands from the project where this snapshot was generated.
#
# Save just's native handler before registering the wrapper. It handles other
# projects, options and unknown prefixes. Known leaves return immediately.
if ! (( $+functions[compdef] )); then
    print -u2 'Run autoload -Uz compinit && compinit before loading just completions.'
    return 1
fi
source <(JUST_COMPLETE=zsh just)
typeset -g _just_more_native=${_comps[just]}
_just_more() {
    local dir=$PWD
    local -a candidates
    while [[ $dir != / && ! -f $dir/Justfile && ! -f $dir/justfile && ! -f $dir/.justfile ]]; do
        dir=$dir:h
    done
    if [[ $dir -ef @ROOT@ && $words[CURRENT] != -* ]]; then
        case "${(j: :)words[2,CURRENT-1]}" in
@CASES@
        esac
    fi
    if (( $#candidates )); then
        _describe 'just commands' candidates
    else
        "$_just_more_native" "$@"
    fi
}
compdef _just_more just
