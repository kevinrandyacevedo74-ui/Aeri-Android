### The short notices at the bottom of the window.

# After unliking several songs at once; Undo sits beside it.
likes-removed = 已移除 { $count } 個喜歡

# An AirPlay or Chromecast speaker picked as the output device wouldn't play; the music
# stays on this computer. { $reason } is one of the airplay- or cast- lines below,
# starting in lower case.
airplay-couldnt-play = 無法在 { $name } 上播放：{ $reason }
airplay-unreachable = 連不上它
airplay-busy = 它正在從別的裝置播放
airplay-needs-pairing = 它要求輸入密碼或配對，目前還不支援
airplay-pairing-refused = 它拒絕配對（Apple TV 請到「設定 › AirPlay 與 HomeKit › 允許取用」設為同一個網路上的任何人）
airplay-no-clock = 它沒有送出時鐘（可能是防火牆擋住了 UDP 連接埠 319 和 320）
airplay-clock-ports = 它的時鐘走 UDP 連接埠 319 和 320，但有別的應用程式佔用了（另一個 AirPlay 應用程式，或 PTP 服務）
# "sysctl …" and "CAP_NET_BIND_SERVICE" are a command and a Linux name: keep them as they are.
airplay-clock-ports-linux = 它的時鐘走 UDP 連接埠 319 和 320，但 Linux 把它們留給 root（用 "sudo sysctl net.ipv4.ip_unprivileged_port_start=319" 放行，或給應用程式 CAP_NET_BIND_SERVICE），也可能是別的應用程式佔用了
airplay-failed = 發生了點問題
# The AirPlay speaker playing hung up (turned off, or another device took it over).
airplay-lost = 已和 AirPlay 喇叭斷線
# Why a Chromecast (Google Cast) speaker wouldn't play, as the airplay- lines above.
cast-refused = 它不肯開始播放（如果它是立體聲組合或群組的一部分，請改選那個）
cast-unreachable = 它連不到這部電腦（可能是防火牆擋住了）
# The Chromecast speaker playing hung up (turned off, or another device took it over).
cast-lost = 已和 Chromecast 喇叭斷線

## Recognize song: the card by the player bar while it listens to what the computer
## plays, and with what Shazam heard.

# The card's window title. Experimental: it uses an unofficial Shazam service.
recognize-overline = 辨識歌曲 · 實驗功能
# The command: in the tray menu, the shortcuts, the palette, and on the search box.
recognize-song = 辨識歌曲
recognize-experimental = 實驗功能
recognize-waiting = 正在等聲音…
recognize-waiting-line = 請在別的應用程式裡播放歌曲
recognize-listening = 正在聽…
recognize-listening-line = 聽到了，讓它繼續播
recognize-identifying = 正在辨識…
recognize-identifying-line = 正在詢問 Shazam
recognize-no-match = 沒有相符的
recognize-no-match-line = Shazam 不認識這首歌
recognize-failed = 無法辨識
recognize-unsupported = 這部電腦錄不到自己播的聲音
recognize-headset-output = 無法監聽耳機輸出。請把聲音輸出切到喇叭再試一次。
recognize-no-device = 沒有可以聽的聲音輸出
recognize-nothing-playing = 現在沒有在播
recognize-device-changed = 聲音輸出變了。再試一次。
recognize-offline = 連不上 Shazam。請檢查網路。
recognize-no-answer = Shazam 沒有回應。過一會兒再試。
recognize-rate-limited = Shazam 需要休息一下。請在 { $secs } 秒後再試。
# Buttons on the card.
recognize-playing = 正在播放
recognize-play = 播放
recognize-playlist = 加入播放清單
recognize-cancel = 取消
recognize-dismiss = 關閉

recognize-android-permission = 請允許使用麥克風來辨識音樂。

recognize-android-wait = 請靠近音樂來源

recognize-android-device = 無法使用麥克風

recognize-android-quiet = 未偵測到音樂，請重試。

android-pip-unavailable = 此裝置不支援子母畫面。

android-data-saver = 節省流量

android-data-desc = 只載入音訊、歌詞和封面，即使用 Wi-Fi 也不載入影片。

android-download-network = 已切換至行動數據，請重新開始下載以確認。

android-original = 最佳原始音質

android-voice = 語音搜尋

android-weekly = 僅透過 Wi-Fi 從 GitHub 自動更新。Android 可能要求確認。

android-saver-on = 已開啟
android-saver-off = 已關閉
android-exclusive = 登入後會登出另一項服務。
