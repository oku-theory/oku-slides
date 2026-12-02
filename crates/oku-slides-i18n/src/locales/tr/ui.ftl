# Uygulama arayüzü (React). ui/src/i18n.ts tarafından “messages” isteğiyle yüklenir.
ui-loading = Yükleniyor…

## Belge

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · düzen paketi
   *[other] { $name } · widget paketi
}
ui-title-rename = Sunuyu yeniden adlandır
ui-title-field = Sunu başlığı
ui-status-unsaved = kaydedilmemiş değişiklikler
ui-status-saved = kaydedildi
ui-status-never-saved = henüz kaydedilmedi
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count } düzen
       *[other] { $count } düzen
    }
   *[other] { $count ->
        [one] { $count } widget
       *[other] { $count } widget
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count } slayt
   *[other] { $count } slayt
} · { $status }
ui-warnings-count = { $count ->
    [one] { $count } uyarı
   *[other] { $count } uyarı
}
ui-warnings-more = { $count ->
    [one] { $count } uyarı daha
   *[other] { $count } uyarı daha
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = Sunu: { $text }
ui-confirm-quit-pack = Değiştirilen paket kaydedilmeden çıkılsın mı?
ui-confirm-quit-theme = Değiştirilen tema kaydedilmeden çıkılsın mı?
ui-confirm-quit-read-only-theme = { $theme } burada kaydedilemez. Bu sekme kapatılıp değişiklikleri kaybedilsin mi?
ui-confirm-update-opener = “{ $deck }”, “{ $pack }” paketinin bu sürümüne güncellensin mi?
ui-confirm-update-opener-copy = “{ $deck }”, “{ $pack }” kopyasına geçirilsin mi?
ui-confirm-update-opener-theme = “{ $deck }”, “{ $pack }” temasının bu sürümüne güncellensin mi?
ui-close-writes-pending = Bu sekme hâlâ kaydediyor: birazdan yeniden kapatın.
ui-confirm-close-writes-pending = Bu sekme hâlâ kaydediyor. Yine de kapatılıp kaydedilmeyenler kaybedilsin mi?
ui-confirm-close-writes-pending-linked = Bu sekme hâlâ kaydediyor ve şu paket sekmeleri kaydedilmeden onunla birlikte kapanacak: { $tabs }. Yine de kapatılıp kaydedilmeyenler kaybedilsin mi?
ui-confirm-close-tab-writes-pending = “{ $tab }” hâlâ kaydediyor. Yine de kapatılıp kaydedilmeyenler kaybedilsin mi?
ui-confirm-quit-read-only-pack = { $pack } burada kaydedilemez. Bu sekme kapatılıp değişiklikleri kaybedilsin mi? Korumak için ajandan onu yeni bir paket olarak kaydetmesini isteyin.
ui-confirm-discard-ok = Kaydetmeden kapat
ui-confirm-update-ok = Güncelle
ui-confirm-update-later = Şimdi değil

## Bildirimler

ui-toast-copied = Kopya kaydedildi
ui-toast-field-gone = Düzenlediğiniz alan artık yok: girdiğiniz metin kayboldu.
ui-toast-edit-replaced = Bu metin siz düzenlerken değişti: sizin sürümünüz onun yerini aldı. Geri al diğerini geri getirir.

## Araç çubuğu

ui-toolbar-undo = Geri al
ui-toolbar-undo-label = Geri al: { $label }
ui-toolbar-redo = Yinele
ui-toolbar-redo-label = Yinele: { $label }
ui-divider-pile = Slayt yığınının genişliği
ui-divider-notes = Ajan akışının genişliği
ui-toolbar-theme = Tema
ui-toolbar-finish = Bitti
ui-pack-deck-only = Yalnızca bu sunuya kaydedilir
ui-toolbar-open = Aç
ui-menu = Menü
ui-menu-new-widget-pack = Yeni widget paketi
ui-menu-new-layout-pack = Yeni yerleşim paketi
ui-menu-new-theme = Yeni tema
ui-toolbar-add-label = Slayta ekle
ui-side-packs = Sununun paketleri
ui-side-packs-update = Sununun paketleri — güncellemeler var
ui-side-panel = Yan panel
ui-side-fold = Yan paneli daralt
ui-side-unfold = Yan paneli genişlet
ui-toolbar-history = Geçmişi göster
ui-toolbar-thumbs-show = Küçük resimleri göster
ui-toolbar-thumbs-hide = Küçük resimleri gizle
ui-toolbar-remove-slide = Slaytı sil
ui-toolbar-remove-hint = Slayt { $n } · ⌘Z ile geri alın

## Geri alma etiketleri

ui-undo-add-widget = “{ $name }” ekle
ui-undo-new-slide = Yeni slayt: { $name }
ui-undo-move-slide = Slaytı taşı
ui-undo-remove-slide = Slaytı sil
ui-undo-remove = Sil
ui-undo-paste = Yapıştır
ui-undo-place-on-grid = Izgaraya yerleştir
ui-undo-move-on-grid = Izgarada taşı
ui-undo-resize-on-grid = Izgarada yeniden boyutlandır
ui-undo-change-anchor = Sabitlemeyi değiştir
ui-undo-move = Taşı
ui-undo-resize = Yeniden boyutlandır
ui-undo-edit-slide = Slaytı düzenle
ui-undo-rename-pack = Paketi yeniden adlandır
ui-undo-rename-deck = Sunuyu yeniden adlandır

## Slayt yığını

ui-pile-slides = Slaytlar
ui-pile-layouts = Düzenler
ui-pile-add-slide = Yeni slayt
ui-pile-drag-hint = Taşımak için sürükleyin · ⌥↑ ⌥↓
ui-slide-alt = Slayt { $n }

## Sahne

ui-stage-rendering = Oluşturuluyor…
ui-stage-elements = Slayt öğeleri
ui-stage-fields = Slayt alanları
ui-stage-edit-text = Metni düzenle
ui-stage-hint-plain = Sonrakine geçmek için Enter veya Tab · iptal için Esc
ui-stage-hint-rich = Sonrakine geçmek için Tab · onaylamak için ⌘ Enter · madde işareti için “- ” · başlık için “# ” · ⌘B kalın, ⌘I italik, ⌘K bağlantı
ui-field = { $kind ->
    [title] Başlık
    [subtitle] Alt başlık
    [kicker] Üst başlık
    [text] Metin
    [body] Gövde
    [author] Yazar
    [date] Tarih
    [organization] Kuruluş
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] Metin
    [card] Kart
    [image] Görsel
    [shape] Şekil
    [chart] Grafik
    [table] Tablo
    [stack] Yığın
   *[other] { $kind }
}
ui-grid-cell = süt. { $cols } · satır { $rows }
ui-ghost-zone = Bölge

## Slayt notları

ui-notes = Slayt araçları
ui-stepper-less = { $label }: bir eksik
ui-stepper-more = { $label }: bir fazla
ui-list-item = öğe
ui-list-add = { $item } ekle
ui-list-remove = { $item } kaldır
ui-list-move = { $item } taşı
ui-list-full = Liste dolu ({ $max })
ui-list-data-header = Liste verileri
ui-list-data-shared = { $count } görünüm tarafından paylaşılıyor
ui-list-data-bind = Veriler
ui-list-data-read-only = Bir sorgudan: salt okunur
ui-list-cell-refused = Bu değer bu alana uymuyor, bu yüzden slayt burada hiçbir şey göstermiyor. Düzeltmek için değeri düzenleyin.
ui-list-cell-refused-query = Bu değer bu alana uymuyor, bu yüzden slayt burada hiçbir şey göstermiyor. Değeri sorgu belirler.
ui-list-cell-refused-unread = Bu değer bu alana uymuyor ve burada gösterilemeyecek kadar uzun.
ui-list-cell-refused-empty = (reddedilen değer)
ui-list-cell-refused-asset = Bu dosya bu alana uymuyor, bu yüzden slayt burada hiçbir şey göstermiyor.
ui-list-cells-refused-more = { $count ->
    [one] { $count } hücre daha uymuyor
   *[other] { $count } hücre daha uymuyor
}
ui-undo-list-move = { $item } taşı
ui-agent-color-other = Başka renk
ui-agent-thread = Ajan
ui-agent-new-conversation = Yeni konuşma
ui-agent-undo-turn = Bu turu geri al
ui-agent-detach = Ajanı ayrı bir pencerede aç
ui-agent-attach = Ajanı ana pencereye geri getir
ui-agent-window-empty = Bu sekme için ajan yok
ui-agent-kept-in-draft = Yazılacak yer yok: metin taslakta tutuldu
ui-agent-panel-missing = Ajan hazır değil: metin taslakta tutuldu
ui-agent-md-table = Kaydırılabilir tablo
ui-draft = Taslak
ui-draft-send = Ajana gönder
ui-draft-send-title = Ajana gönder (⌘↩)
ui-draft-discard = Sil
ui-pasted-image = { $type } { $size }
ui-draft-attachments = Ekler
ui-draft-remove-image = Bu görseli kaldır
ui-attachment-remove = { $name } öğesini kaldır
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } boş.
ui-attach-too-large = { $name }, { NUMBER($mb) } MB sınırını aşıyor.
ui-attach-too-many-images = Taslak alabileceği kadar görsel içeriyor ({ $max }).
ui-attach-too-many-documents = Taslak alabileceği kadar belge içeriyor ({ $max }).
ui-attach-not-ready = Ekler henüz hazır değil: birazdan yeniden deneyin.
ui-attach-too-many-files = Aynı anda çok fazla dosya: sınır { $max }.
ui-image-drop-insecure = Bu sayfa görüntü yerleştiremiyor: uygulamada veya yerel bir adresten açın.
ui-image-drop-too-large = Bu görseller birlikte { NUMBER($mb) } MB sınırını aşıyor.
ui-image-drop-no-room = Bu slaytta görsel için yer yok.
ui-image-drop-not-image = Slayta yalnızca PNG, JPEG, GIF ve WebP görselleri bırakılabilir.
ui-image-drop-shrunk = { $count } görsel boyut sınırına sığması için küçültüldü.
ui-image-drop-animated = { $name } hareketli ve { NUMBER($mb) } MB sınırını aşıyor: küçültülürse yalnızca ilk karesi kalır.
ui-image-drop-unreadable = { $name } bir görsel olarak okunamıyor.
ui-attach-files = Dosya ekle
ui-draft-send-needs-text = Onunla ne yapılacağını söyleyin
ui-agent-state-idle = Ajan
ui-agent-state-starting = Ajan başlatılıyor…
ui-agent-state-working = Ajan çalışıyor…
ui-agent-dock = Devam ediyor
ui-agent-jump = ↓ Geçerli tur
ui-agent-tool-input = Argümanlar
ui-agent-tool-output = Sonuç
ui-agent-sheet = Ajanın sorusu
ui-agent-sheet-keys = 1–4 seç · Enter onayla · E düzenle · Esc iptal
ui-agent-variants = Varyantlar
ui-agent-drawer-keys = Tıkla veya 1–4 · Esc kapatır
ui-agent-confirm = Ajan onayı

## Dikte

ui-dictation = Dikte
ui-dictation-start = Dikte et
ui-dictation-start-title = Dikte et (⌘D)
ui-dictation-type = Ajana yaz
ui-dictation-type-title = Ajana yaz (⌘K)
ui-dictation-agent-stop = Ajanı durdur (⌘⇧D veya Esc)
ui-dictation-agent-working = Ajan çalışıyor…
ui-dictation-agent-working-hint = ⌘⇧D veya Esc durdurur
ui-dictation-finish = Dikteyi bitir
ui-dictation-finish-title = Bitir (⌘D)
ui-dictation-finish-send-title = Bitir ve gönder (⌘D)
ui-dictation-cancel = İptal
ui-dictation-preparing = Dikte hazırlanıyor…
ui-dictation-heard-nothing = Hiçbir şey duyulmadı: mikrofona biraz daha yakın konuşun
ui-dictation-to-cursor = imleç konumuna
ui-dictation-to-draft = taslağa
ui-dictation-downloading = { $name } modeli indiriliyor
ui-dictation-download-progress = %{ $percent } · { $received } / { $total } · yalnızca bir kez
ui-dictation-listening = Dinleniyor · { $time }
ui-dictation-transcribing = Son cümle yazıya dökülüyor…
ui-dictation-stop-in = { $duration } içinde duruyor
ui-dictation-speak = Konuşun, metin burada görünür…
ui-dictation-auto-stop = { $duration } sessizlikten sonra durur
ui-dictation-to-download = İndirilecek: { $size }
ui-dictation-settings = Ayarlar
ui-dictation-language-auto = Otomatik algılama
ui-dictation-model-unavailable = Dil desteklenmiyor
ui-dictation-api-key-missing = { $var } ayarlı değil
ui-hands-free-on = Eller serbest dinleme açık
ui-hands-free-pause = Eller serbest dinlemeyi duraklat veya sürdür (⌘D)
ui-hands-free-paused = Eller serbest dinleme duraklatıldı
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } sn
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## Şablon seçici

ui-picker-new-slide = Yeni slayt
ui-picker-set-mine = { $name } · benim
ui-picker-set-received = { $name } · alınan
ui-picker-keys = Gezinmek için ← → · eklemek için Enter · kapatmak için Esc
ui-picker-close = Kapat
ui-picker-list = Düzenler
ui-widget-picker-filter = Ada, etikete veya açıklamaya göre filtrele
ui-widget-picker-empty = “{ $query }” ile eşleşen widget yok.
ui-widget-picker-list = Widget'lar
ui-widget-picker-keys = Gezinmek için oklar · Eklemek için Enter · Kapatmak için Esc

## Grafik

ui-chart-panel = Grafik
ui-chart-kinds = Grafik türü
ui-chart-kind = { $kind ->
    [line] Çizgi
    [pie] Pasta
    [scatter] Dağılım
    [radar] Radar
    [waterfall] Şelale
   *[bar] Çubuk
}
ui-chart-no-data = Bu grafiğin veri tablosu yok.
ui-chart-options = Grafik seçenekleri
ui-chart-stack = Yığılmış
ui-chart-waterfall-hint = Toplam çubuğu için Toplam'ı işaretleyin.
ui-chart-waterfall-hint-colors = Bir çubuğun rengini satırının sonunda seçin.
ui-chart-colors = Seri renkleri
ui-chart-color-of = { $name } rengi
ui-chart-color-auto = Otomatik
ui-chart-color-pick = Renk { $n }
ui-chart-row-color-header = Çubuk rengi
ui-chart-row-color-of = { $row }. satırın çubuk rengi
ui-chart-column-name = { $col }. sütunun adı
ui-chart-remove-column = Sütunu sil
ui-chart-cell = Satır { $row }, sütun { $col }
ui-chart-remove-row = Satırı sil
ui-chart-add-row = Satır
ui-chart-add-column = Sütun
ui-chart-series = Seri { $n }

## Tablo

ui-table-panel = Tablo
ui-table-options = Tablo seçenekleri
ui-table-header-row = Başlık satırı
ui-table-header-column = İlk sütun başlık olarak
ui-table-striped = Çizgili satırlar
ui-table-alignment = Sütun hizalaması
ui-table-align-of = { $name } hizalaması
ui-table-align = { $align ->
    [start] Baş
    [center] Orta
    [end] Son
   *[auto] Otomatik
}
ui-table-column = Sütun { $n }
ui-table-no-data = Bu tabloda veri yok.
ui-show-as = Şu olarak göster
ui-show-as-table = Tablo olarak göster
ui-show-as-chart = Grafik olarak göster

## Dosyalar

ui-file-open-prompt = Açılacak dosyanın yolu (.oku-slides.pdf, .json veya .pptx)
ui-file-filter-presentations = Sunumlar
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = Farklı kaydet (tam yol)

## Sekmeler

ui-tabs = Açık sunumlar
ui-tab-new = Yeni sekme
ui-tab-close = Sekmeyi kapat
ui-tab-unsaved = Kaydedilmemiş değişiklikler
ui-tab-kind-pack = { $title }, paket{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, tema{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = Tema
ui-preview-theme = Önizleme teması
ui-preview-label = Önizleme:
ui-preview-span = Önizleme alanı
ui-preview-span-full = Tam genişlik
ui-preview-span-half = Yarım
ui-preview-span-third = Üçte bir
ui-tab-move-new-window = Yeni pencereye taşı
ui-tab-move-to = { $n }. pencereye taşı
ui-tab-close-others = Diğer sekmeleri kapat
ui-close-cancel = İptal
ui-disk-replaced-question = { $file } diskte başka bir sunumla değiştirildi.
ui-disk-replaced-overwrite = Üzerine yaz
ui-disk-replaced-save-as = Farklı kaydet…
ui-same-deck-question = { $file }, “{ $title }” sekmesinde açık olan sunumun bir sürümü.
ui-same-deck-merge = O sekmede birleştir
ui-same-deck-apart = Ayrı aç
ui-history = Geçmiş
ui-history-version = { $date } sürümü
ui-history-restore = Geri yükle
ui-history-close = Geçmişi kapat
ui-history-anonymous = Anonim
ui-history-slider = Sunumun sürümleri
ui-history-removed-since = o zamandan beri silindi
ui-history-changed-since = o zamandan beri değişti
ui-history-added-since = o zamandan beri eklenen slaytlar: { $count }
ui-help = Yardım
ui-help-caption = Slayt { $index } / { $count } · salt okunur
ui-slide-previous = Önceki slayt
ui-slide-next = Sonraki slayt
ui-present = Sunum
ui-present-slide = Slayt { $index } / { $count }
ui-present-screen = Tam ekranda sun
ui-help-close = Yardımı kapat
ui-help-search = Yardımda ara
ui-help-search-placeholder = Ara…
ui-help-search-empty = Sonuç yok
ui-help-search-count = { $count } sonuç
ui-widgets-common = Ortak
ui-widgets-new = Yeni widget
ui-widgets-name = Widget adı (küçük harf, rakam ve kısa çizgi)
ui-layouts-name = Düzen adı (küçük harf, rakam ve kısa çizgi)
ui-widgets-name-taken = Bu ad zaten kullanılıyor
ui-widgets-name-letter = Ad bir harfle başlamalıdır
ui-widgets-empty = Bu pakette henüz widget yok.
ui-layouts-new = Yeni düzen
ui-layouts-empty = Bu pakette henüz düzen yok.
ui-confirm-delete-ok = Sil
ui-widgets-preview = Widget önizlemesi
ui-widgets-no-preview = Önizleme yok
ui-widgets-field-bound = Sunuya bağlı: burada salt okunur
ui-widgets-source = Kaynak kod
ui-widgets-settings-tab = Ayarlar
ui-widgets-unsaved = Kaydedilmedi
ui-widgets-in-error = Hatalı widget'lar
ui-widgets-none-in-error = Hiçbir widget'ta hata yok
ui-widgets-open = { $name } widget'ını aç
ui-widgets-delete-named = { $name } öğesini sil
ui-widgets-confirm-delete = “{ $name }” widget'ı silinsin mi?
ui-layouts-confirm-delete = “{ $name }” düzeni silinsin mi?
ui-pile-menu = { $name } için işlemler
ui-pile-menu-rename = Yeniden adlandır
ui-pile-menu-delete = Sil
ui-pile-menu-duplicate = Çoğalt
ui-pack-pile-hint = Taşımak için sürükleyin · ⌥↑ ⌥↓ · Yeniden adlandırmak için çift tıklayın veya F2'ye basın
ui-theme-name = Tema adı
ui-theme-unsaved = Tema değişiklikleri kaydedilmedi
ui-widgets-removed-by-agent = Ajan { $name } widget'ını sildi.
ui-layouts-removed-by-agent = Ajan { $name } düzenini sildi.

## İçe aktar

ui-import-title = PowerPoint sunumunu içe aktar
ui-import-mode = İçe aktarma modu
ui-import-hifi = Aslına uygun kopya
ui-import-hifi-note = Bu sunum için hazırlanmış bir tema ve düzenlerle orijinalin görünümünü korur.
ui-import-retrofit = Düzenlerimi kullan
ui-import-retrofit-note = Slaytları kitaplıktaki düzen paketleri ve bir temayla yeniden kurar.
ui-import-layout-packs = Düzen paketleri
ui-import-theme-default = Varsayılan tema
ui-import-no-packs = Kitaplıkta düzen paketi yok.
ui-import-tune = Ajanla ince ayar yap
ui-import-tune-note = Ajan her slaytı orijinalle karşılaştırır ve farkları düzeltir.
ui-import-tune-note-retrofit = Ajan her slaytı orijinalle karşılaştırır ve düzenlerinizin gösteremediği şekiller için bileşenler tasarlar.
ui-import-tune-unavailable = Kullanılabilir ajan yok: { $reason }
ui-import-submit = İçe aktar
ui-import-busy = İçe aktarılıyor…
ui-import-dismiss-waiting = Bekleyen dosyaları atla ({ $count })
ui-update-available = Oku Slides { $version } kullanıma hazır.
ui-update-install = Yükle ve yeniden başlat
ui-update-see-release = Sürümü gör
ui-update-later = Daha sonra
ui-update-notice-close = Kapat
ui-update-installing = Güncelleme indiriliyor… %{ $percent }
ui-update-downloading = Güncelleme indiriliyor…
ui-update-up-to-date = Oku Slides güncel.
ui-update-check = Güncellemeleri Denetle…
ui-about = Oku Slides Hakkında
ui-about-version = Sürüm { $version }
ui-about-changelog = Yenilikler
ui-about-breaking = uyumsuz
ui-about-close = Kapat

ui-shortcut-theme = tema, temalar, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = Ajanlar için kılavuzlar
ui-guides-edit = Nasıl düzenlenir
ui-guides-use = Nasıl kullanılır
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = Yerleşik
ui-guides-origin-local = Sizin
ui-guides-origin-received = Alınan
ui-guides-approve = Bu kılavuzu onayla
ui-guides-awaiting = Onaylayana kadar ajana gönderilmez.
ui-guides-awaiting-mixed = Onaylamak için bu kılavuzlardaki düzenlemelerinizi geri alın ya da hâlâ bekleyen kılavuzu yeniden yazın veya boşaltın.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = Bu sunum paketler veya temalar getiriyor
ui-received-intro = Her birinin içeriğini kontrol edin. Siz onaylayana kadar kitaplığınıza hiçbir şey girmez ve hiçbir kılavuz ajana ulaşmaz.
ui-received-offline = Paketler ve temalar dosyalarınızı veya ağı okuyamaz.
ui-received-add = Kitaplığıma ekle
ui-received-approve = Kılavuzları onayla
ui-received-dismiss = Tamam
ui-received-later = Sonra
ui-received-install = Kitaplığınıza eklenecek
ui-received-kind-widgets = Widget'lar
ui-received-kind-layouts = Düzenler
ui-received-kind-theme = Tema
ui-received-relation-new-pack = Yeni paket
ui-received-relation-new-version = Yeni sürüm
ui-received-relation-held = Zaten kitaplığınızda
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = Ad alanı: { $namespace }
ui-received-items = İçerik: { $names }
ui-received-more = { $names } ve { $count } tane daha
ui-received-requires = Gerektirir: { $names }
ui-received-tokens = Belirteçler: { $names }
ui-received-fonts = Yazı tipleri: { $names }
ui-received-profiles = { $count } düzen profili
ui-received-code = Typst kodu: { NUMBER($kb) } KB
ui-trace-gone = Bu öğe artık yok
ui-inspector = Denetçi
ui-inspector-data = Veriler
ui-inspector-no-theme = Tema yok
ui-inspector-offer = Ajan tarafından önerildi
ui-data-pane = Veriler
ui-data-pane-close = Verileri kapat
ui-data-pane-resize = Verileri yeniden boyutlandır
ui-data-pane-maximize = Verileri büyüt
ui-data-pane-restore = Verileri küçült
ui-data-shared-by = { $count } görünüm tarafından paylaşılıyor
ui-data-tab = Veriler
ui-data-add = Veri ekle
ui-data-rename = Yeniden adlandır
ui-data-remove = Kaldır
ui-data-column-type = Sütun türü
ui-data-type-text = Metin
ui-data-type-number = Sayı
ui-data-type-integer = Tam sayı
ui-data-type-bool = Evet/hayır
ui-data-type-date = Tarih
ui-data-views = { $count } görünüm
ui-data-unused = Kullanılmıyor
ui-data-size = Sütun: { $columns } · Satır: { $rows }
ui-data-page = { $total } satırdan { $first }–{ $last }
ui-data-previous = Önceki satırlar
ui-data-next = Sonraki satırlar
ui-data-open = Verileri aç
ui-data-add-query = Sorgu ekle
ui-data-kind-manual = Elle girildi
ui-data-kind-query = Sorgu
ui-data-state-pending = Hesaplanıyor…
ui-data-state-ready = Hazır
ui-data-state-failed = Başarısız
ui-data-query-sql = SQL sorgusu
ui-data-query-apply = Uygula
ui-data-query-inputs = Okur:
ui-data-query-edit = Sorguyu düzenle
ui-data-tags-title = Etiketler
ui-data-tags-add = Bu sürümü etiketle
ui-data-tags-name = Etiket adı
ui-data-tags-remove = “{ $name }” etiketini kaldır
ui-data-tags-previous = PREVIOUS bunu okur
ui-data-tags-unreadable = Geçmiş burada yok
ui-themes = Temalar
ui-offer-open = Aç: { $title }
ui-offer-settings = Önerilen ayarlar: { $title }
ui-knowledge-awaiting = { $count ->
    [one] Bu sunum onaylamadığınız { $count } bilgi dosyası içeriyor
   *[other] Bu sunum onaylamadığınız { $count } bilgi dosyası içeriyor
  }: ajan bunları okuyamaz.
ui-knowledge-review = İncele…
ui-knowledge-over-limit = Bilgi tabanı sınırlarını aştı ({ $limits }). Yalnızca dosya silmek onu yeniden sınırların altına indirir: ajandan bazılarını silmesini isteyin.
ui-knowledge-limit-too-many-files = çok fazla dosya
ui-knowledge-limit-file-too-large = çok büyük bir dosya
ui-knowledge-limit-total-too-large = toplam boyut çok büyük
ui-knowledge-dialog-title = Alınan bilgi
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = Göster
ui-knowledge-hide = Gizle
ui-knowledge-hidden-chars = { $count ->
    [one] { $count } gizli karakter ⟨U+…⟩ olarak gösteriliyor.
   *[other] { $count } gizli karakter ⟨U+…⟩ olarak gösteriliyor.
  }
ui-knowledge-approve = Onayla
ui-knowledge-too-large = Bu dosya onaylanamayacak kadar büyük: silin.
ui-knowledge-more = { $count ->
    [one] { $count } dosya daha listelenmedi.
   *[other] { $count } dosya daha listelenmedi.
  }
ui-knowledge-close = Kapat
ui-knowledge-link-broken = Bu dosya bilgi tabanında yok.
ui-knowledge-tree-label = Bilgi dosyaları
ui-knowledge-empty = Bu sunumda henüz bilgi yok.
ui-knowledge-awaiting-badge = Onay bekliyor
ui-knowledge-file-gone = { $path } bilgi tabanından kaldırıldı.
ui-knowledge-trace-gone = Bu dosya artık bilgi tabanında yok
ui-knowledge-truncated = Bu dosyanın geri kalanı ({ NUMBER($kb) } KB) gösterilmiyor.
ui-knowledge-in-history = Geçmişe göz atılırken bilgi tabanı kullanılamaz.
ui-knowledge-header-invalid = Bu dosyanın frontmatter bölümü okunamıyor: ham metni gösteriliyor.
ui-markdown-failed = Bu metin gösterilemedi.
ui-markdown-link-blocked = Bu bağlantı buradan açılamaz.
ui-knowledge-close-file = Dosyayı kapat
ui-knowledge-open-files = Açık dosyalar
ui-knowledge-header-type = Tür
ui-knowledge-header-status = Durum
ui-knowledge-header-tags = Etiketler
ui-knowledge-header-generated = Oluşturuldu
ui-knowledge-header-verified = Doğrulandı
ui-knowledge-header-stale = Güncel değil
ui-knowledge-header-sources = Kaynaklar
ui-knowledge-tab-title = { $name } — Bilgi
ui-data-canvas-tab-title = { $name } — Veriler
ui-knowledge-open = Bilgi tabanı
ui-knowledge-open-failed = Bilgi tabanı gösterilemedi.
ui-tab-open-data-canvas = Veri tuvali
ui-data-canvas-in-history = Sunu geçmişini gösteriyor: geçmiş kapanınca veri tuvali geri gelir.
ui-data-canvas-graph-failed = Veri grafiği okunamadı.
ui-data-canvas-reveal-failed = Slayt gösterilemedi.
ui-data-canvas-previous = önceki sürüm
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = Veri grafiği
ui-data-canvas-aria-node = Bir düğümü seçmek için Enter veya Boşluk tuşuna basın.
ui-data-canvas-aria-edge = Bir bağlantıyı seçmek için Enter veya Boşluk tuşuna basın.
ui-data-canvas-controls = Tuval denetimleri
ui-data-canvas-zoom-in = Yakınlaştır
ui-data-canvas-zoom-out = Uzaklaştır
ui-data-canvas-fit = Görünüme sığdır
ui-data-canvas-minimap = Genel bakış haritası
ui-data-canvas-derive = Yeni türetilmiş veri
ui-data-canvas-derive-more = Ayrıca seçili: { $count }
ui-data-canvas-expand = Tabloyu her zaman göster
ui-data-canvas-columns = Sütunlar
ui-data-picker-title = Hangi veriler?
ui-data-picker-keys = Gezinmek için ↑ ↓ · Seçmek için Enter · İptal için Esc
ui-data-picker-list = Sununun verileri
ui-data-picker-new = Yeni veri
ui-data-picker-failed = Sununun verileri okunamadı.
ui-data-picker-old-chart = Bu sununun Base paketi verilerden eski: bu grafiğin verilerini seçmek için onu Sununun paketleri bölümünde güncelleyin.
