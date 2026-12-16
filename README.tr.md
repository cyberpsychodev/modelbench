# ModelBench · Türkçe

[Windows x64 paketini indir](https://github.com/cyberpsychodev/modelbench/releases/latest/download/modelbench-windows-x64.zip), ZIP dosyasını çıkar ve **modelbench.exe** dosyasını aç. Windows sürümü imzasızdır ve OpenGL destekli bir ekran kartı sürücüsü gerektirir.

İlk açılıştaki veriler simülasyondur. Ollama servisinde kurulu yerel modelleri `ollama list` ile gör. Model adlarını virgülle ayırarak gir. **Run benchmark** her model için bir ısınma turundan sonra ölçüm yapar. **Export JSON** sonuçları kaydeder.

![ModelBench örnek görünüm](docs/preview.png)

PowerShell üzerinden örneği çalıştırmak için çıkarılan klasörde şu komutu kullan.

```powershell
.\modelbench-cli.exe examples\demo.json
```

[Kaynak koddan derleme ve ayrıntılar](README.md)
