# arara: loaded from XDG_DATA_DIRS. Removes arara's entry from
# XDG_DATA_DIRS so child programs see your original value.
if set -q ARARA_FISH_DATA_DIR
	set -gx XDG_DATA_DIRS (string replace -- "$ARARA_FISH_DATA_DIR:" "" "$XDG_DATA_DIRS")
	set -e ARARA_FISH_DATA_DIR
end
