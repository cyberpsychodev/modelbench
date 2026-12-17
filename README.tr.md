# ModelBench · Türkçe

[Windows x64 paketini indir](https://github.com/cyberpsychodev/modelbench/releases/latest/download/modelbench-windows-x64.zip), ZIP dosyasını çıkar ve **modelbench.exe** dosyasını aç. Windows sürümü imzasızdır ve OpenGL destekli bir ekran kartı sürücüsü gerektirir.

İlk açılıştaki veriler simülasyondur. Ollama servisinde kurulu yerel modelleri `ollama list` ile gör. Model adlarını virgülle ayırarak gir. **Run benchmark** her model için bir ısınma turundan sonra ölçüm yapar. **Export JSON** sonuçları kaydeder.

![ModelBench örnek görünüm](docs/preview.png)

PowerShell üzerinden örneği çalıştırmak için çıkarılan klasörde şu komutu kullan.

```powershell
.\modelbench-cli.exe examples\demo.json
```

[Kaynak koddan derleme ve ayrıntılar](README.md)

## Karşılaştırma · v0.2.2

**Compare** sekmesinde iki model seç. Kategori kartlarıyla filtrele, önemli satırları yıldızla ve CSV veya Markdown olarak dışa aktar. Çubukların ölçeği satıra özeldir. Sağda B ile A arasındaki fark ve A’nın mutlak değerine göre yüzde değişim gösterilir.

![Karşılaştırma](docs/compare.png)

[30 ölçüm ve 20 karşılaştırma işlevi](docs/checks.md) · Testleri `cargo test --locked` ile çalıştırabilirsin.

    modelbench-cli --compare examples/demo.json 1 2

Komutun sonuna ölçüm numarası ve üst sınır ekleyebilirsin. B değeri sınırı aşarsa veya tanımsızsa komut hata kodu döndürür. Numaralar 1’den başlar.

## v0.2.0 · Run analytics · Prompt lab

Masaüstü uygulamasında sekmeleri kullan veya doğrudan aç [`--analysis`](docs/analysis.png) / [`--tools`](docs/tools.png).

1. Ortalama üretim hızı
2. P95 toplam süre
3. Hız değişim katsayısı
4. Referans modele göre hız
5. Minimum hız filtresi
6. Kararlılık veya gecikme sıralaması
7. TSV analiz raporu
8. Dört hazır istem
9. İstemi oturum içinde saklama ve çağırma
10. Model etiketlerini rapordan alma ve tekrarları temizleme
