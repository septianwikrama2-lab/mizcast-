--[[
    MizCast Marker — Mizui Studio
    =============================
    Penanda momen (marker) untuk live & rekaman di MizCast Studio / OBS Studio.

    Cara pakai:
      1. Tools > Scripts > tombol + > pilih file ini.
      2. Isi "File catatan marker" (file .txt tujuan) dan label bila perlu.
      3. Settings > Hotkeys > cari "MizCast: Tandai Momen" > tetapkan tombol
         (mis. F9).
      4. Saat live/rekaman, tekan hotkey setiap ada momen seru. Setiap tekanan
         menambahkan satu baris ke file catatan berisi: nomor marker, waktu
         sejak rekaman/stream dimulai (HH:MM:SS), jam dinding, scene aktif,
         dan label. Berguna untuk mencari momen klip saat editing.
      5. Bila opsi chapter aktif dan sedang merekam, marker juga disisipkan
         sebagai chapter di file rekaman (bila format/output mendukungnya,
         mis. Hybrid MP4/MOV).

    Catatan:
      - Waktu sejak mulai dihitung dari event RECORDING_STARTED /
        STREAMING_STARTED. Bila script dimuat di tengah rekaman, hitungan
        dimulai dari saat script dimuat (ditandai "perkiraan" di catatan).
      - File catatan ditulis mode append; folder tujuan harus sudah ada.
]]

obs = obslua

local marker_file   = ""
local marker_label  = "Momen seru"
local use_chapter   = true
local hotkey_id     = obs.OBS_INVALID_HOTKEY_ID
local marker_count  = 0
local rec_started   = nil  -- os.time() saat rekaman mulai
local stream_started = nil -- os.time() saat stream mulai
local started_approx = false

local function format_elapsed(seconds)
	if seconds == nil or seconds < 0 then
		return "--:--:--"
	end
	local s = math.floor(seconds % 60)
	local m = math.floor(seconds / 60) % 60
	local h = math.floor(seconds / 3600)
	return string.format("%02d:%02d:%02d", h, m, s)
end

local function current_scene_name()
	local scene = obs.obs_frontend_get_current_scene()
	if scene == nil then
		return "-"
	end
	local name = obs.obs_source_get_name(scene)
	obs.obs_source_release(scene)
	return name or "-"
end

local function write_marker()
	marker_count = marker_count + 1
	local now = os.time()
	local wall = os.date("%Y-%m-%d %H:%M:%S", now)

	local rec_elapsed = nil
	if rec_started ~= nil then
		rec_elapsed = now - rec_started
	end
	local stream_elapsed = nil
	if stream_started ~= nil then
		stream_elapsed = now - stream_started
	end

	local chapter_note = ""
	if use_chapter and obs.obs_frontend_recording_active() then
		local chapter_name = string.format("%s #%d", marker_label, marker_count)
		if obs.obs_frontend_recording_add_chapter(chapter_name) then
			chapter_note = " | chapter: ya"
		else
			chapter_note = " | chapter: tidak didukung output"
		end
	end

	local approx = ""
	if started_approx and (rec_elapsed ~= nil or stream_elapsed ~= nil) then
		approx = " (perkiraan)"
	end

	local line = string.format(
		"#%d | rekaman %s | stream %s%s | %s | scene: %s | %s%s",
		marker_count,
		format_elapsed(rec_elapsed),
		format_elapsed(stream_elapsed),
		approx,
		wall,
		current_scene_name(),
		marker_label,
		chapter_note)

	if marker_file == nil or marker_file == "" then
		obs.script_log(obs.LOG_WARNING,
			"[MizCast Marker] File catatan belum diisi di Tools > Scripts. Marker: " .. line)
		return
	end

	local f, err = io.open(marker_file, "a")
	if f == nil then
		obs.script_log(obs.LOG_WARNING,
			"[MizCast Marker] Gagal membuka file catatan: " .. tostring(err))
		return
	end
	f:write(line .. "\n")
	f:close()
	obs.script_log(obs.LOG_INFO, "[MizCast Marker] " .. line)
end

local function on_hotkey(pressed)
	if pressed then
		write_marker()
	end
end

local function on_event(event)
	if event == obs.OBS_FRONTEND_EVENT_RECORDING_STARTED then
		rec_started = os.time()
		started_approx = false
	elseif event == obs.OBS_FRONTEND_EVENT_RECORDING_STOPPED then
		rec_started = nil
	elseif event == obs.OBS_FRONTEND_EVENT_STREAMING_STARTED then
		stream_started = os.time()
		started_approx = false
	elseif event == obs.OBS_FRONTEND_EVENT_STREAMING_STOPPED then
		stream_started = nil
	end
end

local function test_button_clicked(props, property)
	write_marker()
	return false
end

----------------------------------------------------------
-- Fungsi-fungsi script OBS
----------------------------------------------------------

function script_description()
	return "MizCast Marker (Mizui Studio)\n\n" ..
		"Tekan hotkey \"MizCast: Tandai Momen\" (atur di Settings > Hotkeys) " ..
		"untuk mencatat timestamp momen seru ke file teks: nomor marker, " ..
		"waktu sejak rekaman/stream dimulai, jam, dan scene aktif. " ..
		"Opsional: sisipkan juga sebagai chapter di file rekaman.\n\n" ..
		"Cocok untuk menandai momen klip saat live TikTok / gaming."
end

function script_defaults(settings)
	obs.obs_data_set_default_string(settings, "marker_file", "")
	obs.obs_data_set_default_string(settings, "marker_label", "Momen seru")
	obs.obs_data_set_default_bool(settings, "use_chapter", true)
end

function script_update(settings)
	marker_file  = obs.obs_data_get_string(settings, "marker_file")
	marker_label = obs.obs_data_get_string(settings, "marker_label")
	use_chapter  = obs.obs_data_get_bool(settings, "use_chapter")
	if marker_label == nil or marker_label == "" then
		marker_label = "Momen seru"
	end
end

function script_properties()
	local props = obs.obs_properties_create()
	obs.obs_properties_add_path(props, "marker_file", "File catatan marker (.txt)",
		obs.OBS_PATH_FILE_SAVE, "File Teks (*.txt);;Semua File (*.*)", "")
	obs.obs_properties_add_text(props, "marker_label", "Label marker",
		obs.OBS_TEXT_DEFAULT)
	obs.obs_properties_add_bool(props, "use_chapter",
		"Sisipkan chapter ke rekaman (bila didukung)")
	obs.obs_properties_add_button(props, "test_button", "Tandai Momen Sekarang (tes)",
		test_button_clicked)
	return props
end

function script_load(settings)
	obs.obs_frontend_add_event_callback(on_event)

	-- Bila script dimuat saat rekaman/stream sudah jalan, mulai hitungan
	-- dari sekarang dan tandai sebagai perkiraan.
	if obs.obs_frontend_recording_active() then
		rec_started = os.time()
		started_approx = true
	end
	if obs.obs_frontend_streaming_active() then
		stream_started = os.time()
		started_approx = true
	end

	hotkey_id = obs.obs_hotkey_register_frontend(
		"mizcast_marker.trigger", "MizCast: Tandai Momen", on_hotkey)
	local hotkey_save_array = obs.obs_data_get_array(settings, "mizcast_marker.trigger")
	obs.obs_hotkey_load(hotkey_id, hotkey_save_array)
	obs.obs_data_array_release(hotkey_save_array)
end

function script_save(settings)
	local hotkey_save_array = obs.obs_hotkey_save(hotkey_id)
	obs.obs_data_set_array(settings, "mizcast_marker.trigger", hotkey_save_array)
	obs.obs_data_array_release(hotkey_save_array)
end
