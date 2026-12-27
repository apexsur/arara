# arara: loaded from XDG_DATA_DIRS. Removes arara's entry from
# XDG_DATA_DIRS so child programs see your original value.
if 'ARARA_NU_DATA_DIR' in $env {
	$env.XDG_DATA_DIRS = ($env.XDG_DATA_DIRS | str replace $"($env.ARARA_NU_DATA_DIR):" '')
	hide-env ARARA_NU_DATA_DIR
}
