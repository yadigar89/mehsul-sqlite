# Rust qeydlərim

## JSON oxu
let metn = fs::read_to_string("fayl.json") -> Result
serde_json::from_str(&metn) -> Result

## SQL
CREATE TABLE IF NOT EXISTS ... -> cədvəl yarat
INSERT INTO cədvəl (sütun) VALUES (?1) -> əlavə et
SELECT ad, qiymet “bu iki sütunu göstər” deməkdir.
FROM mehsullar “mehsullar cədvəlindən” deməkdir.
Beləliklə bütün məhsulların adı və qiyməti qaytarılır.
prepare SQL mətnini bazaya “hazırla” deyə verir. Hələ icra etmir.
Nəticə Result-dur, çünki SQL səhv yazıla bilər.
let mut sorgu yazırıq, çünki sonra onu işlədəndə dəyişir.
query_map sorğunu icra edir və hər sətir üçün sənin yazdığın closure-u çağırır (closure-u artıq bilirsən, |setir| { ... } formasında).
() yenə “əmrə dəyər vermirik” deməkdir.
setir.get(0) birinci sütunu (ad) götürür, setir.get(1) ikinci sütunu (qiymet). Saymaq 0-dan başlayır, siyahı indeksləri kimi.
let ad: String tipi bildirir ki, rusqlite nəyə çevirəcəyini bilsin.
? xəta olsa closure-dan çıxır (bunu bilirsən).
Ok((ad, qiymet)) hər sətir üçün ad və qiyməti cüt (tuple) kimi qaytarır. Tuple iki dəyəri bir yerdə saxlayan sadə qutudur.
query_map iki qat Result qaytarır: bütün sorğu üçün bir dənə, hər sətir üçün ayrıca. Buna görə iki match var.
Xarici match sorğunun özü alındımı deyə yoxlayır.
Daxili for hər sətri bir-bir götürür, match ilə Ok((ad, qiymet)) içindən dəyərləri çıxarır.
Sondakı } main-i bağlayır.
String (clap, long yoxdur) -> mövqeli arqument
WHERE ad LIKE '%söz%' -> sözün bir hissəsi ilə axtar.
DELETE FROM cədvəl WHERE ... -> sil (WHERE unutma!)
UPDATE cədvəl SET sütun = ?1 WHERE ... -> dəyiş (WHERE unutma!)
Subcommand + SQLite: hər əmr üçün enum variantı, match-də SQL

| Layihə | README (ingiliscə) | LICENSE | Test | CI nişanı | About təsviri |
|---|---|---|---|---|---|
| mehsul-axum | + | + | + | + | + |
| mehsul-sqlite | + | + | - | - | - |
| mehsul-cli | + | - | - | - | + |
| kitab_siyahisi | + | - | - | - | - |
| telebe-proqrami | + | - | - | - | - |