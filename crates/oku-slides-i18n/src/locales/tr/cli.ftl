cli-reading = { $path } okunuyor
cli-invalid-deck = geçersiz sunu: { $path }
cli-deck-valid = geçerli sunu: { $slides } slayt
cli-deck-issue = sorun { $code }: { $issue }
cli-rendered = { $pages } sayfa → { $out } (derleme { $compile }, SVG { $svg })
cli-asset-added = varlık { $path } → { $id }
cli-saved = { $path }: { $pages } sayfa, PDF { $pdf } KB, kaynaklar { $sources } KB
cli-opened = { $path }: { $slides } slayt, { $assets } varlık, { $fonts } yazı tipi
cli-extracted = { $dir } konumuna çıkarıldı
cli-knowledge-extracted = bilgi: { $dir } içinde { $files } dosya, { $images } görsel
cli-stripped = { $path }: kaynaksız kopya
cli-pdf-modified = PDF, Oku Slides'dan sonra başka bir araçla değiştirilmiş
cli-tag-bases-unsaved = { $path }: etiketli sürümlerin ({ $tags }) verileri olmadan kaydedildi: bu dosyada o etiketlerde okuma başarısız olacak
cli-iterations = --iterations > 0 olmalı
cli-no-block = sunuda düzenlenecek blok yok
cli-blob-missing = kaynak blob'u bulunamadı
cli-roundtrip-mismatch = yeniden okunan sunu kaydedilenden farklı
cli-bench-world = ortam oluşturma (yazı tipleri)   { $time }
cli-bench-first = ilk derleme                      { $time }  ({ $pages } sayfa)
cli-bench-same = değişiklik olmadan yeniden derleme { $time }
cli-bench-edited-text = Düzenlenen metin { $n }
cli-bench-edit = set_text sonrası yeniden derleme { $time }
cli-bench-svg = tüm slaytların SVG'si            { $time }  (slayt başına { $each })
cli-bench-pdf = PDF dışa aktarımı                { $time }  ({ $size } KB)
cli-bench-embed = kaynak blob'unu gömme           { $time }
cli-bench-extract = blob'u geri okuma               { $time }
cli-bench-roundtrip = sunu gidiş-dönüşü              aynı
cli-bench-history = geçmiş adımı                  ortalama { $mean } ms, p50 { $p50 } ms
cli-serving = Oku Slides (dev) adresi: http://{ $host }:{ $port }
cli-serving-token = { $url } adresini açın (belirteç sunucu durana kadar geçerlidir)
cli-models-dir = dikte modelleri: { $dir }
cli-stopped = sunucu durduruldu
cli-not-found = bulunamadı
cli-bad-request = geçersiz istek: { $reason }
cli-sse-full = zaten çok fazla olay akışı açık
cli-forbidden = istek reddedildi: yerel arayüzden gelmiyor
cli-unauthorized = istek reddedildi: erişim belirteci yok ya da yanlış
cli-exposed = { $host } üzerinde dinleniyor: sunucuya ağdan erişilebilir; yalnızca bu başlatmanın belirtecini sunan istemcilere hizmet verilir. Ağa ihtiyacınız yoksa [serve] host değerini 127.0.0.1 olarak bırakın
cli-imported = { $path }: { $slides ->
       [one] { $slides } slayt
      *[other] { $slides } slayt
    }, { $pages ->
       [one] { $pages } sayfa
      *[other] { $pages } sayfa
    }, { $losses ->
       [one] { $losses } kayıp
      *[other] { $losses } kayıp
    }, { $requests ->
       [one] { $requests } widget isteği
      *[other] { $requests } widget isteği
    }
cli-import-write-failed = içe aktarılan sunu { $path } yazılamadı
cli-import-hifi-no-target = --pack ve --theme yalnızca retrofit modu içindir: yüksek doğruluklu içe aktarma (--mode hifi) kendi paketini ve temasını üretir
cli-import-reference-hifi-only = --reference hifi moduna aittir: retrofit içe aktarma bir referans oluşturmayla karşılaştırılmaz
cli-import-scored = { $witness } ile görsel fark: ortalama { $mean }, { $threshold } üzerinde { $above ->
    [0] hiç slayt yok
   *[other] { $above } slayt
}
cli-import-unscored = { $reason }

cli-about = Oku Slides sunularını oluşturur ve saklar
cli-arg-fonts = Ek yazı tipi klasörü (TTF/OTF); varsayılan: ayarlardaki paths.fonts
cli-cmd-check = Bir sunuyu ve bilgi tabanını denetle
cli-arg-deck = Sunu (JSON veya .oku-slides.pdf)
cli-cmd-render = Her slaytı öğe kutularıyla birlikte SVG olarak oluştur
cli-arg-input = deck.json veya .oku-slides.pdf dosyası
cli-arg-out = Çıktı klasörü
cli-arg-theme = Sununun temasını değiştir: yerleşik ya da kitaplıktaki bir tema, ad alanı, kimliği ya da adıyla
cli-cmd-save = Sunuyu .oku-slides.pdf olarak kaydet (PDF + kaynak blob'u)
cli-arg-output = Yazılacak dosya
cli-arg-assets = Varlık klasörü: her dosya bir sha256:… varlığı olur
cli-arg-embed-fonts = --fonts yazı tiplerini de kaynaklara göm
cli-cmd-open = Bir .oku-slides.pdf dosyasını yeniden aç: sunuyu, varlıklarını ve bilgi tabanını çıkar
cli-arg-extract = deck.json, assets/, fonts/ ve bilgi tabanının (knowledge/) yazılacağı klasör; var olan dosyaların üzerine yazılır, hiçbiri silinmez
cli-cmd-strip = Bir .oku-slides.pdf dosyasını kaynak blob'u olmadan kopyala
cli-cmd-bench = Derleme ve dışa aktarma sürelerini ölç
cli-arg-iterations = Adım başına ölçüm sayısı
cli-cmd-schema = İşlemlerin JSON şemasını yazdır
cli-cmd-serve = Geliştirme sunucusu: arayüz tarayıcıda, Tauri olmadan
cli-arg-serve-input = Açılacak sunu (.oku-slides.pdf veya .json)
cli-arg-port = Bağlantı noktası; varsayılan: ayarlardaki serve.port
cli-arg-ui = Derlenmiş arayüzün klasörü (ui/dist)
cli-cmd-usage = Sunulara kaydedilen ajan kullanımını toplar
cli-arg-usage-decks = Sunular (.oku-slides.pdf veya JSON); birden çok sunuda bulunan bir tur bir kez sayılır
cli-arg-usage-by = Satırları gün, ay, model, ajan, sekme veya sunuya göre gruplar (UTC günleri)
cli-arg-usage-since = Dahil edilen ilk UTC günü (YYYY-AA-GG)
cli-arg-usage-until = Dahil edilen son UTC günü (YYYY-AA-GG)
cli-arg-usage-json = Raporu JSON olarak yazdırır
cli-cmd-import = Bir PowerPoint sunusunu (.pptx) .oku-slides.pdf olarak içe aktar
cli-arg-pptx = PowerPoint sunusu (.pptx)
cli-arg-mode = retrofit: içerik mevcut bir şablon paketi ve tema üzerinde; hifi: aslına uygun kopya, onun için üretilen paket ve tema üzerinde
cli-arg-pack = retrofit için yerleşim paketi (ad alanı, kimlik ya da klasör); tekrarlanabilir, varsayılan essentiel
cli-arg-import-theme = Hedef tema: yerleşik ya da kitaplıktaki bir tema, ad alanı, kimliği ya da adıyla; varsayılan: varsayılan tema
cli-arg-report = İçe aktarma raporunu da (JSON) yaz: kayıplar, yedekler, kapsam
cli-arg-no-system-fonts = hifi modunda sununun yazı tiplerini sistem yazı tipleri arasında arama
cli-arg-reference = hifi modunda her slaytı sununun referans oluşturmasıyla karşılaştır: auto (varsayılan: [import] witness, yoksa office2pdf), office2pdf, soffice (LibreOffice) ya da karşılaştırma (none)

cli-cmd-replay = Bir senaryonun istemlerini bir ajanla adım adım yeniden oynatır
cli-cmd-replay-run = Senaryonun adımlarını tek bir ajanla yeniden oynatır: her adımın slayt görüntüleri, kontrol noktası, yanıtları ve maliyeti
cli-arg-replay-scenario = Senaryo dosyası (scenario.toml)
cli-arg-replay-agent = Ayarlardaki ajan ön ayarı, isteğe bağlı bir modelle (ön-ayar:model); + ile birleştirilen ikisi (basit+karmaşık) tur yönlendiricisini aralarında çalıştırır; varsayılan: ayarlardaki hedefler
cli-arg-replay-steps = Yeniden oynatılacak adımlar: 23..60, 23 veya 23..
cli-arg-replay-from = Bu adımdan sona kadar oynatır, --base kontrol noktasından devam eder
cli-arg-replay-base = Kontrol noktasından devam edilecek önceki bir çalıştırmanın ajan klasörü
cli-arg-replay-variant = instructions/ ve packs/ içeriği çalıştırma için kurulan klasör
cli-arg-replay-keep-pins = Başlangıç destesinin veya kontrol noktasının sabitlediği paketleri ve temaları, ilk adımdan önce kitaplığın güncel sürümüne taşımak yerine koru
cli-arg-replay-fulfilment-judge = Çalıştırmanın karşılanma yargıcı, preset veya preset:model olarak; preset'i confine bildirmelidir; verilmezse kapalı, uygulama ayarlarından asla alınmaz
cli-arg-replay-out = Çalıştırmaların klasörü; varsayılan: senaryonun yanındaki runs/
cli-arg-replay-step-timeout = Her adıma verilen süre, milisaniye cinsinden
cli-cmd-replay-judge = Bir çalıştırma klasörünü yerinde, ölçütlere göre yeniden değerlendir
cli-arg-replay-run-dir = Değerlendirilecek çalıştırmanın ajan klasörü
cli-arg-replay-judge-final-only = Yalnızca son sunumu değerlendir; adımların eski kararları silinir
cli-arg-replay-judge = Değerlendirici komutu, kabuk satırı gibi bölünür ama asla kabukla çalıştırılmaz; varsayılan: claude -p
cli-arg-replay-judge-model = Varsayılan değerlendirici komutunun modeli
cli-arg-replay-judge-samples = Geçiş başına değerlendirici çağrısı, ortalaması alınır (en az 1)
cli-arg-replay-final-judge-samples = Son sunum için değerlendirici çağrısı, ortalaması alınır (varsayılan: --judge-samples)
cli-arg-replay-judge-timeout = Değerlendiriciye her adım için verilen süre, saniye
cli-arg-replay-final-judge-timeout = Değerlendiriciye son sunum için verilen süre, saniye
cli-arg-replay-no-judge = Çalıştırmayı değerlendirme
cli-replay-step = Adım { $step } { $seconds } sn içinde tamamlandı, değişen slaytlar: { $changed }
cli-replay-packs-updated = Başlangıçta paket ve tema güncellemeleri alındı, taşınan sabitlemeler: { $count }
cli-replay-model-not-used = { $used ->
    [none] Ajan model seçimi sunmuyor: { $asked } modeli kullanılmadı.
   *[other] Ajan { $asked } yerine { $used } modeliyle çalıştı: ajanın sunduğu bir model kimliği verin.
}
cli-replay-done = Çalıştırma { $dir } klasörüne yazıldı. Adımlar: { $steps }, bilinen maliyet: { $cost } USD, maliyeti bilinmeyen adımlar: { $unknown }, işaretlenen yanıtlar: { $flagged }
cli-replay-judge-step = Adım { $step } değerlendirildi: { $headline }/5
cli-replay-judge-step-unjudged = Adım { $step } değerlendirilmedi: { $reason }
cli-replay-judge-final = Son sunum değerlendirildi: { $headline }/5
cli-replay-judge-final-unjudged = Son sunum değerlendirilmedi: { $reason }
cli-replay-judged = { $dir } çalıştırması yeniden değerlendirildi. Bilinen maliyet: { $cost } USD, maliyeti bilinmeyen geçişler: { $unknown }
cli-replay-no-manifest = paket klasöründe manifest.json yok
cli-replay-stack-closed = ajan, tur bitmeden olay göndermeyi bıraktı
cli-replay-no-tab = yeniden oynatma çalışma alanında sekme yok
cli-replay-error-read = { $path } okunamıyor: { $message }
cli-replay-error-toml = { $path } geçerli bir senaryo değil: { $message }
cli-replay-error-missing-file = Adım { $step } için { $path } dosyası bulunamadı
cli-replay-error-path-outside-scenario = Adım { $step } için { $path } yolu senaryo klasörünün dışında
cli-replay-error-unsorted-steps = Adım { $step } sırasız: adım numaraları artmalı
cli-replay-error-empty-scenario = { $path } senaryosunda adım yok
cli-replay-error-bad-range = Geçersiz adım aralığı “{ $text }”: 23..60, 23 veya 23.. bekleniyordu
cli-replay-error-bad-weights = Geçersiz puan ağırlıkları: { $reason }
cli-replay-error-unanswered-ask = Hiçbir kural veya varsayılan, ajanın “{ $question }” sorusunu yanıtlamıyor
cli-replay-error-choice-not-offered = “{ $question }” sorusunun yanıtı seçenekleri arasında değil: { $labels }
cli-replay-error-rule-kind-mismatch = “{ $question }” için { $rule } kuralı { $field } belirliyor; { $ask } türündeki bir soru bunu kabul etmez
cli-replay-error-bad-agent = Geçersiz ajan “{ $text }”: ön-ayar, ön-ayar:model veya + ile birleştirilmiş ikisi bekleniyordu
cli-replay-error-run-record-invalid = Geçersiz çalıştırma kaydı { $path }: { $message }
cli-replay-error-write = { $path } yazılamıyor: { $message }
cli-replay-error-unknown-preset = “{ $preset }” adlı ajan ön ayarı yok; bilinen ön ayarlar: { $known }
cli-replay-error-pack-refused = { $pack } paketi reddedildi: { $diagnostics }
cli-replay-error-out-dir-tracked = Çıktı klasörü { $path } bir git deposunda ve yok sayılmıyor: .gitignore dosyasına ekleyin veya başka bir klasör seçin
cli-replay-error-out-dir-check = git'in { $path } çıktı klasörünü izleyip izlemediği belirlenemiyor: { $message }
cli-replay-error-missing-checkpoint = Devam edilemiyor: adım { $step } kontrol noktası eksik ({ $path })
cli-replay-error-step-failed = Adım { $step } başarısız: { $error }; run.json tamamlanan adımları saklar
cli-replay-error-theme-refused = “{ $theme }” teması uygulanamıyor: { $message }
cli-replay-error-pack-update-refused = Başlangıç destesi bir paket veya tema güncellemesini reddetti: { $message }
cli-replay-error-no-step-in-range = { $range } içinde senaryonun hiçbir adımı yok
cli-replay-error-run-exists = Çalıştırma klasörü { $path } zaten var
cli-replay-error-verdict-parse = Değerlendiricinin yanıtı geçerli bir karar değil: { $message }
cli-replay-error-judge-error = Değerlendirici başarısız oldu: { $message }
cli-replay-error-judge-timeout = Değerlendirici { $seconds } sn içinde yanıt vermedi
cli-replay-error-child-timeout = Komut { $seconds } sn içinde bitmedi
cli-replay-error-child-failed = Komut başarısız oldu ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = Komut { $limit } bayttan fazla yazdı
cli-replay-error-child-spawn = { $program } başlatılamıyor: { $message }
cli-replay-error-bad-judge-command = Geçersiz değerlendirici komutu “{ $text }”: { $message }
cli-replay-error-judge-not-found = Değerlendirici programı { $program } bulunamadı
cli-replay-error-scenario-mismatch = { $run } çalıştırması { $scenario } senaryosunun bir çalıştırması değil: { $reason }
cli-replay-error-duplicate-agent = { $agent } aracısı iki kez verildi: her aracının kendi çalıştırma klasörü olmalı
cli-replay-error-agents-failed = Başarısız olan aracılar: { $agents }
cli-replay-error-router-unavailable = Tur yönlendiricisi çalışamıyor: { $message }
cli-cmd-replay-compare = Çalıştırmaları bir HTML sayfasında yan yana karşılaştır: puanlar, ilk çalıştırmayla farklar, maliyet ve slayt görselleri
cli-arg-replay-compare-runs = Karşılaştırılacak çalıştırmaların ajan klasörleri (en az iki); ilki farkların referansıdır
cli-arg-replay-compare-out = Yazılacak HTML dosyası; varsayılan: ilk çalıştırmanın klasörünün yanında compare.html
cli-replay-compare-row = { $agent }: genel puan { $headline } (ilkine göre { $delta }), adımların ortalaması { $steps }, maliyet { $cost } USD, maliyeti bilinmeyen geçişler: { $unknown }, işaretlenen yanıtlar: { $flagged }
cli-replay-compare-routes = { $agent }: basit { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } geri dönüş
   *[other] { $fallbacks } geri dönüş
}
cli-replay-compare-cache = { $agent }: girdinin %{ $share } kadarı istem önbelleğinden okundu
cli-replay-compare-cache-unknown = { $agent }: önbellekten okunan pay bilinmiyor (önbellek sayısı olmayan bir adım)
cli-replay-compared = Karşılaştırma { $path } dosyasına yazıldı
cli-replay-agent-failed = { $agent } başarısız oldu: { $error }
cli-replay-error-compare-too-few = Karşılaştırmak için en az iki çalıştırma gerekir
cli-replay-error-compare-mismatch = Bu çalıştırmalar karşılaştırılamaz: { $field } bakımından farklılar
replay-report-started = başladı { $at }
replay-report-judge = hakem { $model } · rubrik { $rubric }
replay-report-not-judged = değerlendirilmedi
replay-report-resumed = { $step }. adımdan, { $run } çalıştırmasının { $checkpoint } kontrol noktasından devam edildi
replay-report-totals = Toplamlar
replay-report-cost = maliyet { $cost } USD
replay-report-unknown-turns = maliyeti bilinmeyen { $unknown } geçiş
replay-report-duration-flagged = süre { $seconds } sn · işaretlenen yanıtlar: { $flagged }
replay-report-seconds = { $seconds } sn
replay-report-cache = önbellekten okunan %{ $share }
replay-report-fulfilment = { $agent }: karşılanma yargıcı, maliyet { $cost } USD (ajan ve yargıç maliyetinin %{ $share }, maliyeti bilinmeyen { $unknown }), eksik bulunan { $found }, hiçbir şey { $nothing }, başarısız { $failed }, tanınmayan { $other }
replay-report-step = Adım { $id }
replay-report-skipped = atlandı
replay-report-manual-edit = elle düzenleme
replay-report-step-unknown = (adım senaryoda yok)
replay-report-reference-text = Referans metni
replay-report-reference = Referans
replay-report-substitutions = Değiştirmeler
replay-report-slides = Slaytlar
replay-report-judge-title = Hakem
replay-report-answers = Yanıtlar
replay-report-warning = uyarı: { $text }
replay-report-stopped = durduruldu: { $reason }
replay-report-error = hata: { $text }
replay-report-deck = Sunum
replay-report-final-deck = Son sunum
replay-report-verdict = puan { $headline }/5 · yayılım { $spread } · örnek { $samples }
replay-report-sample = Örnek { $n }
replay-report-slide-comment = slayt { $slide }: { $comment }
replay-report-unjudged = değerlendirilmedi: { $reason }
replay-report-raw-output = Hakemin ham çıktısı
replay-report-layout-richness = yerleşim zenginliği
replay-report-widget-craft = widget kalitesi
replay-report-hierarchy-polish = hiyerarşi özeni
replay-report-defects = kusurlar
replay-report-instruction-fidelity = yönergelere uyum
replay-report-fact-fidelity = gerçeklere uyum
replay-report-picture-unavailable = { $caption } (görsel yok)
replay-report-flagged = işaretlendi (varsayılan)
replay-report-comparison = Karşılaştırma
replay-report-comparison-title = Karşılaştırma - { $scenario }
replay-report-vs-first = İlk çalıştırmaya göre puanlar
replay-report-col-agent = ajan
replay-report-col-headline = puan
replay-report-col-steps-mean = adımların ortalaması
replay-report-col-cost = maliyet (USD)
replay-report-col-duration = süre
replay-report-col-flagged = işaretlenen yanıtlar
replay-report-col-routes = rotalar
replay-report-routes = basit { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } geri dönüş
   *[other] { $fallbacks } geri dönüş
}
replay-report-col-lint = slayt denetimi
replay-report-col-cache = önbellekten okunan
replay-report-percent = %{ $share }
replay-report-lint = { $total ->
    [0] slayt denetimi: bulgu yok
   *[other] slayt denetimi: { $counts }
}
replay-report-lint-blocking = { $errors } engelleyici
replay-report-step-missing = adım bu çalıştırmada yok
replay-report-final-decks = Son sunumlar
replay-report-cost-unknown = { $cost } (+maliyeti bilinmeyen { $unknown } geçiş)
replay-report-train-title = Eğitim
replay-report-train-best = en iyi varyant { $path }
replay-report-train-curve = Yineleme başına eğitim puanı
replay-report-train-iterations = Yinelemeler
replay-report-train-col-train = { $agent } eğitim
replay-report-train-col-holdout = { $agent } denetim
replay-report-train-col-kept = tutuldu
replay-report-train-col-reason = neden
replay-report-train-col-rationale = gerekçe
replay-report-train-diff = Başlangıç varyantına göre en iyi varyant
replay-report-train-binary = İkili dosya, gösterilmiyor
replay-report-train-unchanged = En iyi varyant başlangıç varyantıdır
cli-replay-error-variant-layout = { $path } varyantı reddedildi: { $reason }
cli-replay-error-bad-train-config = Geçersiz eğitim seçeneği: { $reason }
cli-replay-error-baseline-failed = Temel yeniden oynatma puan vermedi: { $reason }
cli-replay-error-train-not-resumable = Eğitim sürdürülemiyor: { $reason ->
       [no-setup] train.json dosyası --resume öncesinden kalma ve hiçbir kurulum kaydetmiyor
       [older-format] train.json dosyası, puanlarını bu sürümün okuyamadığı daha eski bir sürüm tarafından yazılmış
       [scenario-differs] senaryo eğitimdekinden farklı
       [train-range-differs] eğitim aralığı kaydedilenden farklı
       [holdout-range-differs] denetim aralığı eğitimdekinden farklı
       [start-variant-differs] başlangıç varyantı eğitimdekinden farklı
       [judge-differs] hakem eğitimdekinden farklı
       [judge-samples-differ] hakem örneği sayısı eğitimdekinden farklı
       [final-judge-samples-differ] son sunumdaki hakem örneği sayısı eğitimdekinden farklı
       [rubric-differs] rubrik eğitimdekinden farklı
       [pins-frozen-in-training] eğitim sabitlemelerini dondurdu: --keep-pins ile sürdürün
       [pins-adopted-in-training] eğitim kitaplığın sabitlemelerini benimsedi: --keep-pins olmadan sürdürün
       [train-base-differs] eğitim aralığının başladığı kontrol noktası kaydedilenden farklı
       [holdout-base-differs] denetim aralığının başladığı kontrol noktası eğitimdekinden farklı
       [agents-differ] ajanlar eğitimdekilerden farklı
       [baseline-scores-missing] eğitimin temel puanları eksik
       [scores-mismatch] eğitimin puanları ajanlarıyla uyuşmuyor
       [note-missing] { $path } notu eksik
      *[best-variant-changed] en iyi varyant { $path } tutulduğundan beri değişti
    }
cli-replay-error-unknown-cost = { $turns } tur veya çağrının maliyeti bilinmiyor: eğitime devam etmek için --allow-unknown-cost verin
cli-replay-error-optimizer-wrote-outside = Optimize edici varyant klasörü dışında { $path } dosyasını değiştirdi: eğitim durduruldu
cli-replay-error-optimizer-failed = Optimize edici başarısız oldu: { $message }
cli-replay-error-child-io = { $program } çıktısı okunamıyor: { $message }
cli-replay-error-guard-too-many-files = { $root } eğitim sırasında izlenecek { $limit } öğeden fazlasını içeriyor
cli-replay-error-judge-samples-too-few = Eğitim, son sunum için en az 2 değerlendirici örneği gerektirir, { $samples } değil
cli-replay-error-base-step-failed = Temel çalıştırma { $path } içindeki { $step }. adım başarısız oldu: oradan devam edilemez
cli-cmd-replay-train = Talimat ve paket varyantları eğit: bir optimize edici önerir, yeniden oynatmalar ve hakem puanlar
cli-arg-replay-train-base = Her iki aralığın kontrol noktalarından devam ettiği önceki bir çalıştırmanın ajan klasörü
cli-arg-replay-train-train = Varyantların eğitildiği adımlar: 23..60, 23 veya 23..
cli-arg-replay-train-holdout = Bir varyantın gerilemediğini denetlemek için ayrılan adımlar
cli-arg-replay-train-iterations = Temelden sonraki en fazla yineleme sayısı
cli-arg-replay-train-max-cost = USD cinsinden maliyet sınırı: ulaşılınca yeni yineleme başlamaz
cli-arg-replay-train-out = Eğitim klasörü; varsayılan: senaryonun yanındaki train/
cli-arg-replay-train-variant = Başlangıç varyantı klasörü (instructions/ ve packs/); varsayılan: yerleşik talimatlar
cli-arg-replay-train-optimizer = Optimize edici komutu, kabuk satırı gibi bölünür ama asla kabukla çalıştırılmaz; varsayılan: claude -p
cli-arg-replay-train-optimizer-timeout = Optimize ediciye her öneri için verilen süre, saniye
cli-arg-replay-train-final-judge-samples = Her aralığın son sunumu için değerlendirici çağrısı, ortalaması alınır (en az 2)
cli-arg-replay-train-allow-unknown-cost = Bazı çağrılar maliyet bildirmediğinde eğitime devam et
cli-arg-replay-train-resume = Çıktı klasöründeki eğitimi, tamamlanmış ve değerlendirilmiş çalıştırmalarını yeniden kullanarak sürdür
cli-replay-train-done = Eğitim { $dir } içine yazıldı. Yineleme: { $iterations }, en iyi varyant: { $best }, bilinen maliyet: { $cost } USD, maliyeti bilinmeyen çağrı: { $unknown }
cli-replay-error-bad-optimizer-command = Geçersiz iyileştirici komutu “{ $text }”: { $message }
cli-replay-error-optimizer-not-found = İyileştirici programı { $program } bulunamadı
