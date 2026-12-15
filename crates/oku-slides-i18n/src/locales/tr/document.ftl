pdf-unreadable = PDF okunamıyor
pdf-unsupported-version = Bu PDF, Oku Slides'ın daha yeni bir sürümüyle yazılmış
pdf-corrupted = Bu PDF'teki kaynaklar bozuk
pdf-write = PDF yazılamadı

render-compile = Sunu oluşturulamadı
render-pdf = PDF dışa aktarımı başarısız oldu
render-no-page = Bu sayfa mevcut değil
render-image = Slayt görüntüsü oluşturulamadı

render-setup = Oluşturucu başlatılamadı
render-missing-image = eksik görsel
diagnostic-error = hata
diagnostic-warning = uyarı
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = ipucu: { $hint }
diagnostic-unknown-color = temada “{ $name }” rengi yok: ink-muted ile çiziliyor
diagnostic-recolor-failed = görsel yeniden renklendirilemiyor ({ $mode }): olduğu gibi çiziliyor
render-chart-failed = grafik çizilemedi

registry-bad-pack-id = Geçersiz paket tanımlayıcısı: { $id }
registry-base-pack-broken = Yerleşik paket bozuk ({ $file }); uygulamayı yeniden yükleyin.
registry-duplicate-pack = Sununun iki paket { $pack } değerini paylaşıyor.
registry-compile = Paketin widget'ları derlenemedi
registry-missing = Paket widget'larını bildirmiyor
render-timeout = Oluşturma { $seconds } sn'den uzun sürdü ve durduruldu
render-out-of-memory = Oluşturma { $mib } MiB'den fazla bellek gerektirdi ve durduruldu
render-worker-lost = Oluşturma işlemi durdu: { $reason }
render-frame = Oluşturma işleminden okunamayan ileti geldi: { $reason }
render-page-too-large = Bu slayt önizleme için çok büyük ({ $mib } MiB'den fazla, çoğu zaman çok büyük bir görsel yüzünden). Yine de PDF veya PNG olarak dışa aktarılabilir.
render-stale = Oluşturma değiştirildi; yeniden deneyin
render-pack-disabled = “{ $pack }” paketinin widget'ları bu oturum için devre dışı
render-protocol = Oluşturma işlemi Oku Slides'ın başka bir sürümüne ait; uygulamayı yeniden başlatın
render-chart-ink = Bu koyu temada kullanılabilir “{ $color }” rengi yok; grafikleri okunamaz olurdu
render-remote = Oluşturma işlemi isteği tamamlayamadı: { $reason }
registry-schema-remote = Geçersiz widget kaydı: { $message }
probe-not-probed = Henüz denetlenmedi: paketin widget'larına ayrılan süre doldu. Bir sonraki işlemede denetlenecek.
probe-too-many-files = Pakette { $max } widget dosyasından fazlası var: bu dosya yüklenmedi.
probe-too-large = { $max } KiB'tan büyük: yüklenmedi.

import-unreadable = Bu sunu okunamıyor
import-not-a-presentation = Bu dosya bir PowerPoint sunusu değil
import-protected = Bu sunu şifreli veya eski .ppt biçiminde: önce .pptx olarak kaydedin
import-too-large = Bu sunu içe aktarılamayacak kadar büyük
import-output-too-large = Ortaya çıkacak sunu, içe aktarma için izin verilen boyutu aşar
import-no-profiles = Seçilen düzen paketleri hiçbir profil önermiyor.
import-generated-registry = Bu içe aktarma için oluşturulan düzenler geçerli değil.
import-generated-pack = Bu içe aktarma için oluşturulan düzenlerin bildirimi yazılamıyor.
import-plan-refused = Bu içe aktarma için oluşturulan sunu geçerli değil.
import-loss-list-levels = Liste düzeyleri tek düzeye indirildi
import-loss-merged-cells = Birleştirilmiş hücreler ayrıldı
import-loss-percent-stacked = %100 yığılmış grafik yığılmış olarak gösterildi
import-loss-chart-format = Grafiğin { $format } sayı biçimi korunmadı
import-loss-run-style = { $effect ->
    [underline] Altı çizili biçim kayboldu
    [strike] Üstü çizili biçim kayboldu
    [baseline] Üst simge veya alt simge kayboldu
    [caps] Büyük harfler kayboldu
    [font] Bir bölümün yazı tipi kutununkiyle değiştirildi
    [tracking] Bir bölümün harf aralığı kutununkiyle değiştirildi
    [weight] Normal bölüm kutu gibi kalın gösterildi
    [slant] Düz bölüm kutu gibi italik gösterildi
   *[highlight] Vurgulama kayboldu
}
import-loss-transform = Döndürme, çevirme veya kırpma kayboldu
import-loss-color-dropped = { $color } renginin temada yakın bir rengi yok: tema rengi kullanıldı
import-loss-text-truncated = Metin sınırlara sığması için kısaltıldı
import-loss-table-truncated = Tablo sınırlara sığması için kısaltıldı
import-loss-chart-truncated = Grafik verileri sınırlara sığması için kısaltıldı
import-loss-opaque = { $reason ->
    [media] Video veya ses içe aktarılmadı (yedek görüntü yok)
    [ole] Gömülü nesne içe aktarılmadı (yedek görüntü yok)
    [math] Denklem içe aktarılmadı (yedek görüntü yok)
    [smartart] SmartArt içe aktarılmadı (yedek görüntü yok)
   *[unknown] Desteklenmeyen nesne içe aktarılmadı (yedek görüntü yok)
}
import-loss-smartart-layout = Çizimi olmayan SmartArt: metni kartlar halinde yerleştirildi, diyagram düzeni kayboldu
import-loss-unsupported-image = { $format } biçimindeki görüntü içe aktarılmadı
import-loss-hidden-slide = Gizli slayt görünür olarak içe aktarıldı
import-loss-effects = Gölgeler, yansımalar ve 3B efektler kayboldu
import-loss-series-dropped = Pasta grafik tek bir seri gösterir: { $kept } korundu, { $dropped } çıkarıldı
import-loss-repeated-decor = { $slides } slaytta tekrarlanan “{ $text }” üst veya alt bilgisi atlandı: tema kendisininkini çizer
import-loss-no-slot = İçerik atlandı: seçilen düzende ona yer yok
import-loss-moved-to-notes = Metin konuşmacı notlarına taşındı: kapakta ona yer yok
import-loss-items-dropped = Slaytta çok fazla öğe var: { $dropped } öğe atlandı
import-loss-page-fitted = Kaynak sayfa ({ $width } × { $height } pt) 16:9 değil: içerik ölçeklendi ve ortalandı
import-loss-paragraph-style = Bir paragrafın hizalaması, satır aralığı, paragraf aralığı veya girintisi kutununkine uyarlandı
import-loss-shape-style = { $effect ->
    [gradient] Degrade düz renk olarak gösterildi
    [picture] Dolgu resmi şeklin çerçevesine uzatıldı
    [dash] Kesikli çizgi düz gösterildi
    [arrow] Çizginin ok uçları çizilmedi
   *[geometry] Bilinmeyen şekil dikdörtgen olarak gösterildi
}
import-loss-layout-dropped = Bir paket için çok fazla düzen: “{ $layout }” için widget yok; slaytları boş widget'ı kullanır ve süslemesini öğe olarak alır
import-loss-decor-truncated = Süsleme bir paket dosyasının boyutuna sığması için kısaltıldı: { $omitted } öğe atlandı
import-loss-table-style = Tablo stili yaklaşık: kendi hücre arka planları, kenarlıkları, sütun genişlikleri, satır yükseklikleri veya metin boyutları kayboldu
import-loss-overflow = “{ $element }” öğesi slaytın kenarını aşıyor
import-loss-empty-data = Verisi olmayan tablo veya grafik: hiçbir şey yerleştirilmedi
import-reference-unavailable = Görsel puan yok: { $cause ->
    [timeout] referans oluşturma çok uzun sürdü
    [memory] referans oluşturma çok fazla bellek kullandı
    [pages] referans oluşturmada sunudaki { $deck } sayfaya karşılık { $reference } sayfa var
    [missing] LibreOffice (soffice) bulunamadı; yolunu import.soffice içinde belirtin
    [refused] LibreOffice bulundu ancak burada çalışamıyor; import.soffice içinde betik yerine ikili dosyasını belirtin (…/LibreOffice.app/Contents/MacOS/soffice)
   *[failed] referans oluşturucu sunuyu okuyamadı
}
import-region-suspect = Fark bir kenara bırakıldı, referans işleyicinin bilinen bir hatası: { $limit ->
    [autofit] PowerPoint ölçek kaydetmediğinde kutusuna sığdırılan metni küçültür
    [tracking] harf aralıklı metni daha geniş çizer
    [chart] grafikleri yalnızca yaklaşık olarak çizer
    [default_font] yazı tipini yalnızca sunumun varsayılanlarının belirttiği metni kendi yedek yazı tipiyle çizer
    [no_substitute] bu yazı tipi için yedeği yok ve onu başka bir yazı tipiyle çizer
    [smart_art_style] SmartArt metnini kendi stiliyle çizer
   *[smart_art] SmartArt metnini fazla küçük çizer
}
import-font-substituted = { $family } yerine uyumlu ölçülere sahip { $by } kullanıldı
import-font-missing = { $family } bulunamadı: metin { $by } yazı tipini kullanıyor
import-font-restricted = { $family }: lisansı bazı stillerin sunuya gömülmesini yasaklıyor; bu stillerdeki metin diğer stilleri kullanıyor
import-font-restricted-substituted = { $family } sunuya gömülemez (lisans): yerine uyumlu ölçülere sahip { $by } kullanıldı
import-font-restricted-missing = { $family } sunuya gömülemez (lisans): metin { $by } yazı tipini kullanıyor
import-font-too-large = { $family }: dosyalar desteye gömülemeyecek kadar büyük; metin { $by } yazı tipini kullanıyor
import-font-missing-no-fallback = { $family } ve temanın gövde yazı tipi bulunamadı: metin motorun varsayılan yazı tipiyle gösterilir
import-font-too-large-no-fallback = { $family }: dosyalar desteye gömülemeyecek kadar büyük ve temanın gövde yazı tipi de yok: metin motorun varsayılan yazı tipiyle gösterilir
import-font-restricted-no-fallback = { $family } sunuya gömülemez (lisans) ve temanın gövde yazı tipi de yok: metin motorun varsayılan yazı tipiyle gösterilir
import-warning-effect-ignored = Efekt içe aktarılmadı: { $detail }
import-warning-approximated = Yaklaşık olarak gösterildi: { $detail }
import-warning-unreadable-item = Okunamayan öğe atlandı: { $detail }
import-warning-unreadable-part = Okunamayan bölüm: { $detail }
import-warning-missing-part = Eksik bölüm: { $detail }
import-warning-unsupported-chart = Desteklenmeyen grafik: { $detail }
import-warning-unsupported-image = Desteklenmeyen görüntü biçimi: { $detail }
import-warning-oversized-image = Görüntü içe aktarılamayacak kadar büyük (piksel sayısı): { $detail }
import-warning-external-image = Dosya dışına bağlı görüntü içe aktarılmadı: { $detail }
import-warning-unsafe-svg = SVG görüntüsü güvenli olmayan içerikten arındırıldı veya atıldı: { $detail }
import-warning-unknown-table-style = Bilinmeyen tablo stili: { $detail }
import-warning-unsafe-link = Bağlantı reddedildi: { $detail }
import-warning-nesting-too-deep = İç içe yerleştirme çok derin, kesildi: { $detail }
import-warning-font-embedded-unreadable = Gömülü yazı tipi okunamadı: { $detail }
import-warning-truncated = Çok fazla uyarı: sonrakiler atlandı
render-chart-too-many-values = çizilecek çok fazla değer ({ $count }, en çok { $max })

lint-at-slide = slayt { $number } ({ $slide })
lint-at-element = slayt { $number } ({ $slide }), öğe { $element }
lint-underfilled = { $at }: içerik, gövde alanının yalnızca %{ $fill } kadarını dolduruyor; içerik ekleyin, büyütün ya da daha seyrek bir düzen seçin
lint-empty-body = { $at }: { $kind ->
    [headings] gövdede yalnızca başlık satırları var, içerik yok; altlarına içeriği yazın ya da slaydı kaldırın
   *[empty] başlığın altındaki gövde boş; başlığın duyurduğu içeriği yazın ya da slaydı kaldırın
}
lint-overflow = { $at }: { $side ->
    [page] başka bir sayfaya taşıyor; metni kısaltın ya da slaytı bölün
    [right] sağ kenarı { $pt } pt aşıyor; kısaltın ya da daraltın
   *[bottom] alt kenarı { $pt } pt aşıyor; metni kısaltın ya da slaytı bölün
}
lint-overlap = { $at }: metni { $with } üzerine çiziliyor (küçüğün %{ $pct } kadarı); birini taşıyın ya da boyutunu değiştirin
lint-placeholder = { $at }: { $field } hâlâ “{ $text }” yer tutucusunu içeriyor; gerçek metni yazın
lint-title-count = { $at }: başlığı { $said } diyor, ama içeriğindeki hiçbir grupta o kadar öğe yok (en büyüğünde { $shown } var); başlığı ve slaytı uyumlu hâle getirin
lint-param-weights-count = { $at }: { $param } oranında { $columns } sütun için { $parts } parça var, bu yüzden sütunlar eşit çiziliyor; { $columns } parçalı bir oran ya da equal seçin
lint-param-zero-total = { $at }: { $param } değerlerinin toplamı sıfır, bu yüzden öğe boş çizilir; en az bir bölüme sıfırdan büyük bir değer verin
lint-param-negative-value = { $at }: { $param } içindeki bir değer sıfırdan küçük, bu yüzden öğe boş çizilir; sıfır ya da daha büyük bir değer kullanın
lint-param-missing-target = { $at }: ilerleme modunda { $param } yok, bu yüzden çubuk boş çizilir; çubuğu dolduran değeri girin
lint-param-target-not-positive = { $at }: { $param } değeri sıfırdan büyük değil, bu yüzden çubuk boş çizilir; sıfırdan büyük bir hedef girin
lint-param-unknown-endpoint = { $at }: { $param } içindeki bir bağlantı “{ $from }” ile “{ $to }” arasında, ama bu anahtarlardan biri hiçbir öğeye ait değil, bu yüzden çizilmez; var olan bir öğenin anahtarını kullanın
lint-param-self-link = { $at }: { $param } içindeki bir bağlantı “{ $key }” öğesini kendisine bağlıyor, bu yüzden çizilmez; iki farklı öğeyi bağlayın
lint-param-duplicate-link = { $at }: { $param } içindeki “{ $from }” → “{ $to }” bağlantısı iki kez verilmiş, bu yüzden bir kez çizilir; kopyayı kaldırın
lint-param-cycle = { $at }: { $param } içindeki “{ $from }” → “{ $to }” bağlantısı bir döngüyü kapatıyor, bu yüzden çizilmez; bağlantıları tek yöne çevirin
lint-param-duplicate-key = { $at }: { $param } içinde birden çok öğe “{ $key }” anahtarına sahip, bu yüzden yalnızca ilki çizilir; her öğeye kendi anahtarını verin
lint-param-missing-cells = { $at }: { $param } içindeki bir satırda { $expected } sütun için { $found } değer var, bu yüzden eksik olanlar boş çizilir; eksik değerleri ekleyin
lint-param-extra-cells = { $at }: { $param } içindeki bir satırda { $expected } sütun için { $found } değer var, bu yüzden fazla olanlar çizilmez; bunları silin
lint-param-several-recommended = { $at }: { $param } içindeki { $count } öğe önerilen olarak işaretli, bu yüzden yalnızca ilki vurgulanır; yalnızca birini bırakın
lint-param-span-columns = { $at }: { $param } { $span } sütuna yayılıyor ama yalnızca { $columns } sütun var, bu yüzden ilk hücre tek boyutta çiziliyor; sütun ekleyin ya da tek sütuna yayılan bir değer seçin
lint-unchanged-slides = { $slides }: görüntü değişmedi, yani kullanıcının gördüğü hiçbir şey değişmedi; bunu yapıldı diye bildirmeyin; düzenin veya widget'ın ayarlananı okuduğunu kontrol edin (akış yuvasındaki bir çerçeve, modunun yok saydığı bir parametre)
lint-unchanged-deck = sunumun görünümü değişti ama hiçbir slaytın görüntüsü değişmedi, yani kullanıcının gördüğü hiçbir şey değişmedi; bunu yapıldı diye bildirmeyin; bir slaytın ayarlananı okuduğunu kontrol edin (hiçbir widget'ın kullanmadığı bir token, zaten geçerli bir tema)
lint-unavailable = Yazma tamamlandı, ancak slayt lint'i çalışamadı ({ $reason }), bu yüzden hiçbir bulgu bildirilmiyor: temiz demeden önce sunumu deck_outline ile kontrol edin.
lint-reason-stale = sunumun son oluşturması tamamlanmadı
lint-review-unavailable = Sunum incelemesi çalışamadı ({ $reason }), bu yüzden uyarıları hakkında hiçbir şey bilinmiyor: temiz demeden önce sunumu deck_outline ile kontrol edin.
review-text-gone = İstenmeden sunumdan kaldırıldı: { $tokens }. Bunun kasıtlı olduğunu doğrulayın.
review-text-gone-more = İstenmeden sunumdan kaldırıldı: { $tokens } ve { $more } tane daha. Bunun kasıtlı olduğunu doğrulayın.
review-text-stale = “{ $old }” ifadesi { $done } üzerinde “{ $new }” oldu, ancak eski ifade { $left } üzerinde duruyor. İstek kapsıyorsa değişikliği oraya da uygulayın.
review-list-more = { $list } ve { $more } tane daha
lint-count-2 = iki
lint-count-3 = üç
lint-count-4 = dört
lint-count-5 = beş
lint-count-6 = altı, alti
lint-count-7 = yedi
lint-count-8 = sekiz
lint-count-9 = dokuz
# Left empty on purpose: "on" also means "front" and "pre-", so it would raise false counts.
lint-count-10 = { "" }
lint-count-measures = yıl, yil, ay, hafta, gün, gun, saat, dakika, saniye, milyon, milyar, bin, kez, kat, defa, kg, km, gb, tb, mb, usd, eur, tl, try, dolar, euro, ocak, şubat, mart, nisan, mayıs, haziran, temmuz, ağustos, eylül, ekim, kasım, aralık
lint-count-labels = adım, aşama, faz, bölüm, kısım, sayfa, slayt, seviye, tur, sürüm, versiyon, gün, hafta, yıl, çeyrek, no, modül, ders, ek, şekil, tablo, madde, yüzde
lint-count-ranks = en iyi, en kötü, ilk, top
lint-param-short-trend = { $at }: { $param } içindeki bir eğilimde tek sayı var, bu yüzden mini grafik çizilmez; en az iki sayı ver veya kaldır
lint-param-gauge-range = { $at }: { $param } içindeki bir göstergenin maksimumu minimumunun üstünde değil, bu yüzden yalnızca yolu çizilir; minimumun üstünde bir maksimum ayarla
