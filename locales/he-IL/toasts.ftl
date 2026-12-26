### The short notices at the bottom of the window.

# After unliking several songs at once; Undo sits beside it.
likes-removed = { $count ->
    [one] הוסר לייק אחד
    [two] הוסרו שני לייקים
   *[other] הוסרו { $count } לייקים
}

# An AirPlay or Chromecast speaker picked as the output device wouldn't play; the music
# stays on this computer. { $reason } is one of the airplay- or cast- lines below,
# starting in lower case.
airplay-couldnt-play = לא ניתן להפעיל ב-{ $name }: { $reason }
airplay-unreachable = לא ניתן להתחבר אליו
airplay-busy = הוא תפוס בהפעלה ממכשיר אחר
airplay-needs-pairing = הוא דורש סיסמה או צימוד, שעדיין אינם נתמכים
airplay-pairing-refused = הוא סירב להתחבר (ב-Apple TV יש להגדיר Settings › AirPlay and HomeKit › Allow Access לכל מי שנמצא באותה רשת)
airplay-no-clock = הוא לא שלח את השעון שלו (ייתכן שחומת אש חוסמת את יציאות UDP 319 ו-320)
airplay-clock-ports = השעון שלו מגיע ביציאות UDP 319 ו-320, שאפליקציה אחרת משתמשת בהן (אפליקציית AirPlay אחרת, או שירות PTP)
# "sysctl …" and "CAP_NET_BIND_SERVICE" are a command and a Linux name: keep them as they are.
airplay-clock-ports-linux = השעון שלו מגיע ביציאות UDP 319 ו-320, ש-Linux שומרת למשתמש root (אפשר לאפשר אותן באמצעות "sudo sysctl net.ipv4.ip_unprivileged_port_start=319", או להעניק לאפליקציה את CAP_NET_BIND_SERVICE), או שאפליקציה אחרת משתמשת בהן
airplay-failed = משהו השתבש
# The AirPlay speaker playing hung up (turned off, or another device took it over).
airplay-lost = החיבור לרמקול AirPlay אבד
# Why a Chromecast (Google Cast) speaker wouldn't play, as the airplay- lines above.
cast-refused = הוא לא מתחיל להשמיע (אם הוא חלק מזוג סטריאו או מקבוצה, כדאי לבחור אותם במקומו)
cast-unreachable = הוא לא הצליח להתחבר למחשב הזה (ייתכן שחומת אש חוסמת אותו)
# The Chromecast speaker playing hung up (turned off, or another device took it over).
cast-lost = החיבור לרמקול Chromecast אבד

## Recognize song: the card by the player bar while it listens to what the computer
## plays, and with what Shazam heard.

# The card's window title. Experimental: it uses an unofficial Shazam service.
recognize-overline = זיהוי שיר · ניסיוני
# The command: in the tray menu, the shortcuts, the palette, and on the search box.
recognize-song = זיהוי שיר
recognize-experimental = ניסיוני
recognize-waiting = ממתין לצליל…
recognize-waiting-line = אפשר להפעיל את השיר באפליקציה אחרת
recognize-listening = מאזין…
recognize-listening-line = שומע אותו, יש להמשיך להשמיע
recognize-identifying = מזהה…
recognize-identifying-line = שואל את Shazam
recognize-no-match = לא נמצאה התאמה
recognize-no-match-line = Shazam לא מכיר את השיר הזה
recognize-failed = הזיהוי נכשל
recognize-unsupported = המחשב הזה לא יכול להקליט את מה שהוא מנגן
recognize-headset-output = אי אפשר להאזין לאוזניות. יש להעביר את פלט השמע לרמקולים ולנסות שוב.
recognize-no-device = אין פלט שמע להאזנה
recognize-nothing-playing = שום דבר לא מתנגן
recognize-device-changed = פלט השמע השתנה. יש לנסות שוב.
recognize-offline = לא ניתן להתחבר ל-Shazam. יש לבדוק את החיבור.
recognize-no-answer = Shazam לא ענה. יש לנסות שוב בעוד רגע.
recognize-rate-limited = { $secs ->
    [one] Shazam צריך הפסקה. יש לנסות שוב בעוד שנייה אחת.
    [two] Shazam צריך הפסקה. יש לנסות שוב בעוד שתי שניות.
   *[other] Shazam צריך הפסקה. יש לנסות שוב בעוד { $secs } שניות.
}
# Buttons on the card.
recognize-playing = מתנגן עכשיו
recognize-play = הפעלה
recognize-playlist = הוספה לפלייליסט
recognize-cancel = ביטול
recognize-dismiss = סגירה

recognize-android-permission = יש לאפשר גישה למיקרופון לזיהוי מוזיקה.

recognize-android-wait = יש להתקרב למקור המוזיקה

recognize-android-device = המיקרופון אינו זמין

recognize-android-quiet = לא זוהתה מוזיקה. נסו שוב.

android-pip-unavailable = תמונה בתוך תמונה אינה זמינה.

android-data-saver = חיסכון בנתונים

android-data-desc = שמע, מילים ועטיפות ללא וידאו גם בחיבור Wi-Fi.

android-download-network = החיבור עבר לנתונים סלולריים. יש להפעיל מחדש את ההורדה לאישור.

android-original = האיכות המקורית הטובה ביותר

android-voice = חיפוש קולי

android-weekly = עדכונים אוטומטיים מ-GitHub דרך Wi-Fi בלבד. ייתכן שיידרש אישור של Android.

android-saver-on = פעיל
android-saver-off = כבוי
android-exclusive = כניסה לחשבון תנתק אותך מהשירות האחר.
