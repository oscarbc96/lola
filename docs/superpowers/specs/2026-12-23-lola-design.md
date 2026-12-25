# Lola: document de disseny

Data: 2026-12-23. Estat: **aprovat per construir**.

Lola és una app perquè els cambrers d'un restaurant prenguin comandes de pressa.
Les pantalles ja estan aprovades al [llenç de disseny](https://claude.ai/artifact/UMUxmUcqUxadrSk2T4wiZx)
(privat). Aquest document diu com ha de funcionar i com es construeix. Si el
llenç i el document es contradiuen, mana el llenç en l'aspecte i el document en
el comportament.

Marques: **[D]** decidit per l'Oscar, **[P]** proposta nostra, es pot canviar.

## 1. Per què

Avui les comandes, el compte i el cobrament van a mà i en paper. El cambrer
perd temps apuntant, caminant fins a cuina i fent sumes. Lola ha de fer que
prendre una comanda sigui més ràpid que el bloc, i que cuina i barra la vegin a
l'instant.

Es considera un èxit si:

- Una ronda de 4 begudes s'envia en menys de 10 segons, amb una mà.
- Un cambrer nou pren una comanda completa sense que ningú li ho expliqui.
- Una caiguda del wifi no fa perdre ni duplica cap comanda.

## 2. Objectius, no objectius i antiobjectius

**Objectius de la primera versió**

- Un sol local, amb 15 taules a dins i 20 a la terrassa. **[D]**
- Una sola app Android amb quatre rols: cambrer, cuina, barra i administració. **[D]**
- Carta, menú del dia, vins i begudes, amb variacions, components i al·lèrgens. **[D]**
- Comandes per seccions i botó "Marxar". **[D]**
- Compte per articles, a parts iguals o barrejat. **[D]**
- Tot funciona a la xarxa del local, sense internet. **[D]**

**No objectius ara:** iOS (més endavant, amb el mateix nucli), web, impressora,
datàfon, reserves, estadístiques, control d'estoc de magatzem, més d'un local.

**Antiobjectius: seria un fracàs si**

- Un toc hagués d'esperar la xarxa.
- Una comanda no enviada semblés enviada.
- Una al·lèrgia es perdés pel camí.
- Calgués internet, un compte al núvol o un tècnic per obrir el restaurant.

## 3. Restriccions

- Mini PC al local, amb cable a l'encaminador. **[D]**
- Mòbils per als cambrers, tauletes Android a cuina i barra. **[D]**
- Diversos cambrers poden tocar la mateixa taula alhora. **[D]**
- Components natius d'Android: Jetpack Compose i Material 3. **[D]**
- El repositori és públic: mai hi entren dades del local, contrasenyes ni claus.
- Android 10 (API 29) o superior. **[P]**

## 4. Enfocaments considerats

| | Com és | A favor | En contra |
|---|---|---|---|
| **A. Compose, nucli Rust i servidor Rust (triat)** | L'app és una capa fina; les regles, la cua i la sincronització són en Rust, via UniFFI | Les mateixes regles al mòbil i al servidor; continua sense wifi; iOS reaprofita el nucli; ja tenim el muntatge fet | Cal compilar Rust per a Android i mantenir el pont |
| B. App Kotlin i servidor a part | Tot l'Android en Kotlin | Muntatge més senzill | Regles escrites dues vegades, i una tercera per a iOS |
| C. Web servida pel mini PC | Una pàgina per a tothom | Res per instal·lar | Pitjor sense wifi i en segon pla; descartada, sense web |

L'Oscar ha triat **A**. **[D]**

## 5. Arquitectura

```
 Mòbils cambrers   Tauleta cuina   Tauleta barra   Admin (qualsevol)
        \               |               |               /
         \______________|  wifi local   |______________/
                        |  TLS + WebSocket
                 lola-server (Rust, mini PC)
                        |
                     SQLite  -->  còpies de seguretat
```

El servidor és l'única font de veritat. Cada dispositiu té una còpia local per
pintar a l'instant i una cua amb el que encara no s'ha confirmat.

### Peces

| Ruta | Què fa | Depèn de |
|---|---|---|
| `crates/core/domain` | Tipus, ordres, esdeveniments i regles pures: seccions, marxar, preus, divisió, al·lèrgens. Sense xarxa ni disc | res |
| `crates/core/protocol` | Missatges entre app i servidor, amb versió | `domain` |
| `crates/core/sqlite` | Obrir SQLite i migracions només cap endavant | res |
| `crates/core/i18n` | Textos en català, castellà i anglès | res |
| `crates/core/client` | Còpia local, cua, reconnexió i sincronització | `domain`, `protocol`, `sqlite` |
| `crates/mobile/ffi` | Pont UniFFI: vistes a punt per pintar | `client`, `i18n` |
| `apps/server` | Binari `lola-server`: xarxa, permisos, dades i còpies | `domain`, `protocol`, `sqlite` |
| `apps/android` | Pantalles Compose | `ffi` |

Regla bàsica: **Kotlin no decideix res**. Demana una vista al
nucli (`TableView`, `KitchenView`, `BillView`...), la pinta i envia l'acció. Si
canvia alguna cosa, el nucli avisa amb `on_changed(tipus)` i la pantalla torna a
demanar la vista. Sense sondeig periòdic.

### Base ja muntada

Pont UniFFI i les seves tasques, projecte Gradle, tema, i18n, base de SQLite,
`mise`, `hk`, `gitleaks`, `cargo-deny` i GitHub Actions. El servidor segueix
tres idees: un sol escriptor, esdeveniments numerats i reprendre des de l'últim
número.

## 6. Sincronització

1. Cada acció és una **ordre** amb un identificador únic creat al dispositiu
   (UUIDv7). Es desa a la cua local i la pantalla canvia de seguida.
2. El servidor la processa en una transacció: comprova permisos i regles,
   actualitza l'estat, afegeix esdeveniments amb el número següent (`seq`) i
   desa el resultat sota l'identificador.
3. Si arriba dues vegades, torna el resultat desat. No es duplica mai res.
4. Els esdeveniments van a tots els dispositius. En reconnectar, cadascun
   demana "tot des del 1234"; si queda massa enrere, rep una còpia sencera.
5. Les ordres d'un dispositiu s'apliquen en l'ordre en què es van fer. La cua
   sobreviu a tancar l'app i a reiniciar el mòbil.

L'app mostra sempre un dels tres estats: **enviada**, **enviant** o **no
enviada, cuina encara no la veu**. "Enviada" vol dir confirmada pel servidor i
desada a disc. Si la tauleta de cuina o de barra fa més de 15 segons que no
respon, els cambrers veuen "Cuina no està connectada: avisa-la de paraula", i en
tornar rep tot el que faltava. **[P]**

### Quina ocupació de la taula

Cada cop que s'obre una taula es crea una **ocupació** amb identificador propi, i
tota ordre hi fa referència. **[P]**

- Dos cambrers obren la mateixa taula lliure sense wifi: el servidor ajunta les
  dues comandes a la primera ocupació i avisa tots dos.
- La comanda en cua era d'una ocupació ja tancada, encara que la taula torni a
  tenir gent: mai entra al compte dels nous. Va al cas "ja tancada" de sota.

### Cua i identitat **[P]**

- Cada ordre desa quin cambrer la va fer. Canviar de cambrer no toca la cua.
- Canviar de rol espera que la cua sigui buida. Si l'admin desvincula un aparell,
  les ordres pendents es queden al mòbil, visibles, per tornar-les a prendre.
- Començar el torn amb PIN necessita el servidor. Un torn començat continua
  sense wifi.

### Sense wifi

Es pot: veure taules i carta, prendre comandes, marxar i moure plats. Tot queda
en cua. No es pot: cobrar o tancar taules **[D]**, canviar de rol, administrar
ni vincular.

### Conflictes

| Cas | Resultat |
|---|---|
| Dos cobraments alhora | Val el primer; l'altre veu "Ja cobrada" **[D]** |
| Arriba una comanda en cua per a una taula ja tancada | No s'aplica. El cambrer rep un avís fix i tria: obrir la taula amb aquesta comanda o descartar-la **[P]** |
| Un article en cua s'ha esgotat | La resta de la comanda entra. Aquella línia no va a cuina, i el cambrer rep l'avís per canviar-la o treure-la **[P]** |
| El preu ha canviat mentre estava en cua | Val el preu que va veure el cambrer **[P]** |
| Es marxa una secció ja marxada | No passa res |
| S'anul·la un plat que cuina ja prepara | S'accepta i cuina rep l'avís |

Una comanda que arriba amb més de 2 minuts de retard mostra a cuina l'hora en
què es va prendre. **[P]**

## 7. Regles de la comanda

### Seccions i marxar **[D]**

- Ordre: Primer de tot, Primers, Segons, Torn extra (tants com calgui) i Postres.
  A la pantalla, Begudes va a dalt i "+ Nova secció" al final.
- Cada article té una secció habitual. El cambrer el pot arrossegar a una altra,
  begudes incloses.
- Les begudes surten "ara" i van directes a barra, si no són dins una secció.
- En enviar surt la primera secció, tret que el cambrer la posi en "Espera".
  "Tot junt" ho envia tot.
- Si la taula ja té seccions esperant, només surten les anteriors a aquestes.
- Si només hi ha begudes i alguna surt "ara", les begudes posades en seccions esperen.
- "Marxar" fa sortir la secció següent. Hi ha 5 segons per desfer.
- Si es combina picar i menú, el picar surt primer.
- Cuina veu les seccions que esperen, en gris: "No preparis".

"Marxar" s'envia de seguida i "Desfer" n'envia la contrària. Així, si el mòbil
s'apaga, la secció no es queda sense sortir. Si cuina ja ha començat, desfer
compta com un canvi i genera avís. **[P]**

### Estat de cada unitat

`espera -> per preparar -> preparant -> llest -> portat`, o `anul·lat`.

- A cuina: primer toc "Preparant", segon "Llest", tercer ho desfà. **[D]**
- A barra un sol toc deixa la beguda preparada. **[D]**
- El que és llest surt al cambrer a "Per portar" fins que toca "Portat". **[D]**
- Cuina i barra ordenen per antiguitat, la més vella primer. Per a una secció
  marxada, l'antiguitat compta des del Marxar. **[D]**

### Canvis després d'enviar

Moure o anul·lar un plat ja enviat avisa cuina, i una beguda avisa barra. L'avís
es queda en groc fins que toquen "Vist". **[D]** L'app només demana confirmació
quan costa tirar enrere. **[D]**

Qualsevol cambrer pot moure o anul·lar el que no estigui portat ni pagat. **[P]**
Un plat ja portat es pot treure del compte amb confirmació, i queda anotat qui ho
ha fet. **[P]** La barra pot treure o corregir begudes del compte, no plats. **[P]**

### Articles

- **Variacions:** les obligatòries s'obren soles (punt de la carn); les
  opcionals, mantenint premut. Poden tenir suplement.
- **Components:** la llista del que porta; un toc en treu un ("sense ceba").
- **Menú del dia:** és un article més. Es trien els plats per comensal, amb nota
  a cada un. Amb un primer o un segon és "mig menú"; amb dos és el preu sencer, i
  cada plat de més hi suma el "plat extra". Postres i beguda del menú hi van
  incloses, i alguns plats porten suplement. Cada plat és una unitat a part per a
  cuina: té la seva secció, es marxa i s'anul·la sol. Al compte, el menú és un sol
  article. "Menú 1, 2, 3" només ordena els menús: no hi ha seients, i en cobrar
  es toca què paga cadascú.
- **Comanda especial:** text lliure, destí cuina o barra i preu opcional. Si no
  en té, cal posar-lo abans de cobrar; 0 vol dir que convida la casa.
- **Esgotat:** el marquen cuina, barra, cambrer o administració, i es veu a tot
  arreu a l'instant. També es pot dir "en queden 3": baixa sol, i a zero queda
  esgotat. No es reposa sol: algú l'ha de reactivar. **[P]**
- El preu i el nom es copien a la comanda en enviar-la: canviar la carta no
  altera comptes oberts.

### Al·lèrgens

- Els 14 al·lèrgens de la UE, amb tres valors per component: en conté, traces, no.
- Els de l'article surten dels components, i se'n poden afegir a mà.
- Treure un component treu els seus al·lèrgens, però no els afegits a mà.
- La taula té les seves al·lèrgies. La carta marca què hi xoca i què en té
  traces; cuina i barra ho veuen en vermell.
- **"Sense dades" mai es mostra com a segur.** Un article sense revisar surt
  com "Falten al·lèrgens".
- L'al·lèrgia viatja dins de cada comanda. Si es posa després d'enviar, genera
  un avís.
- Un canvi d'al·lèrgies diu què s'afegeix i què es treu respecte del que es veia
  en obrir la pantalla, mai la llista sencera. Així dos mòbils alhora, o un sense
  connexió, no s'esborren res l'un a l'altre. Si un en treu una i l'altre la torna
  a posar, es queda.
- La taula té també una nota lliure ("menú 2, molt greu"). Val l'última que
  s'escriu, i una de buida d'un mòbil que no l'havia vist no l'esborra. Surt al
  tiquet de cuina i, si canvia després d'enviar, genera un avís.
- L'app informa, però no substitueix preguntar a cuina.

## 8. Compte i cobrament

- Cobren cambrer i barra. **[D]** Lola calcula i anota que s'ha pagat; no mou
  diners ni desa com s'ha pagat. **[P]**
- Els imports són cèntims enters, IVA inclòs. Mai decimals flotants.
- **Per articles:** cada persona paga el seu; un article es pot repartir (una
  ampolla entre quatre).
- **Parts iguals:** els cèntims que sobren van a les primeres parts, i la suma
  sempre quadra.
- **Barrejat:** primer qui paga el seu, i la resta es divideix.
- Si s'afegeix alguna cosa amb parts ja pagades, les pagades no canvien i el que
  falta es reparteix entre les pendents. **[P]**
- Cada pagament parcial es pot desfer mentre la taula és oberta. Per treure un
  article ja pagat, primer es desfà aquell pagament. No hi ha saldos negatius. **[P]**
- Es pot canviar de manera de dividir a mig cobrar: el que ja s'ha pagat compta, i
  la nova manera s'aplica a la resta. **[P]**
- Es tanca quan falta 0. Tancar amb plats per servir demana confirmació. El
  tancament es pot desfer mentre la taula no es torni a obrir.
- Una taula preparada no desapareix de barra: queda a "Pendents de cobrar" fins
  que algú la tanca. **[D]**

### Avís fiscal, a resoldre abans d'estrenar

Lola **no emet tiquets ni factures** i la pantalla de compte ho ha de dir. Tot i
així, un programa que calcula i registra cobraments podria entrar a la normativa
espanyola de sistemes de facturació (Verifactu). Les dates conegudes són l'1 de
gener de 2027 per a societats i l'1 de juliol per a autònoms, amb notícies d'un
altre ajornament que no hem pogut confirmar. **Cal preguntar-ho a la gestoria.**
No bloqueja la construcció, però sí l'ús del cobrament al local.

## 9. Vincular, rols i seguretat

### Vincular un dispositiu **[D]**

Administració tria el rol i ensenya un QR amb: nom i contrasenya del wifi,
adreça del servidor, empremta del seu certificat, codi d'un sol ús i rol. El codi
val 10 minuts i un sol dispositiu. L'app escaneja, Android demana acceptar el
wifi, i ja està. Sense càmera: s'entra al wifi a mà i s'escriuen adreça i codi.

- **Primer dispositiu:** `lola-server vincula-admin`, al mini PC, mostra el QR al
  terminal. Serveix també si es perd el PIN d'administració. **[P]**
- Després de 5 codis erronis seguits, el codi queda anul·lat. **[P]**

### Rols

| | Cambrer | Cuina | Barra | Admin |
|---|---|---|---|---|
| Prendre comandes, marxar, portar | sí | no | només a la taula Barra | no |
| Marcar preparat | no | plats | begudes | no |
| Marcar esgotat | sí | sí | sí | sí |
| Cobrar i tancar | sí | no | sí | no |
| Carta, menú, taules, equip, dispositius | no | no | no | sí |

El rol és del dispositiu i es canvia tocant el nom. Cambrer, cuina i barra es
canvien lliurement; entrar a administració demana PIN. **[D]** A cuina i barra no
hi ha PIN: les accions queden amb el nom de l'aparell. **[P]** El cambrer s'identifica amb el seu PIN en començar el torn, i cada
acció queda amb el seu nom. El servidor comprova els permisos; l'app només amaga
botons. La sessió d'administració caduca als 15 minuts sense ús. **[P]**

### Protecció **[P]**

- Tot va per TLS amb un certificat propi del servidor. El dispositiu només
  accepta l'empremta del QR. En vincular a mà, desa la del primer contacte.
- Cada dispositiu té una clau pròpia, desada al Keystore d'Android; el servidor
  en guarda només el resum. Desvincular la invalida a l'acte.
- Els PIN es desen amb Argon2 i límit d'intents.
- La contrasenya del wifi es desa xifrada al servidor amb una clau en un fitxer a
  part. Mai surt als registres.
- Recomanat: un wifi només per al personal, separat del dels clients.

## 10. Android i la xarxa local

Aquests punts poden fer fallar el producte sencer; es proven primer.

- **Permís de xarxa local.** Amb `targetSdk 37`, Android 17 exigeix el permís
  `ACCESS_LOCAL_NETWORK` en temps d'execució. Sense ell, la connexió caduca sense
  dir per què. L'app el demana en vincular, explica per a què serveix i detecta
  si es retira.
- **Wifi sense internet.** Android pot preferir les dades mòbils si el wifi no té
  internet. L'app demana una xarxa wifi sense exigir internet i hi lliga el
  procés (`bindProcessToNetwork`), perquè els sòcols de Rust també hi vagin.
- **Afegir el wifi:** `ACTION_WIFI_ADD_NETWORKS` des d'Android 11. A Android 10,
  s'ensenya la contrasenya per entrar-hi a mà.
- **Si canvia l'adreça del mini PC:** l'app el busca per mDNS (`_lola._tcp`) i
  en comprova l'empremta. Recomanem reservar-li l'adreça a l'encaminador.
- **Cuina i barra** mantenen la pantalla encesa i sonen amb cada comanda nova.
- **Mòbil a la butxaca:** mentre dura el torn, un servei en primer pla (amb la
  notificació fixa d'Android) manté la connexió amb la pantalla apagada. La cua es
  buida sola i "Per portar" fa vibrar el mòbil. S'atura en acabar el torn. Si
  algú força el tancament de l'app, la cua s'envia en tornar-la a obrir. **[P]**

### Instal·lar i actualitzar **[P]**

L'APK signat es baixa de GitHub Releases el primer cop. Després, el servidor el
porta incorporat i ofereix l'actualització per la xarxa local; Android demana
confirmar-la. L'app i el servidor es diuen la versió en connectar, i el servidor
accepta la versió actual i l'anterior del protocol.

Google estendrà el 2027 a tot el món la verificació de desenvolupadors per a apps
instal·lades fora de Play. Cal registrar-hi l'app abans; hi ha comptes limitats a
20 dispositius sense document d'identitat, i ens podrien bastar.

## 11. Servidor i dades

- `lola-server` és un sol binari per a Linux, servei de systemd, port 7420. **[P]**
- Tokio i axum amb WebSocket, rustls, i SQLite en mode WAL amb `synchronous=FULL`:
  si marxa la llum, no es perd cap comanda confirmada.
- Un sol fil escriu; les lectures van a part.
- **Dades principals:** `articles`, `components`, `allergens`, `variations`,
  `daily_menus`, `tables`, `staff`, `devices`, `sittings` (una taula ocupada),
  `sections`, `units`, `payments`, `events` i `commands` (per no duplicar).
- Els noms de codi són en anglès i els textos de l'app surten d'i18n.
- `events` es conserva 7 dies. Els comptes tancats es conserven fins que
  administració els esborri. **[P]**
- **Còpies:** cada nit a les 5:00 i en tancar el servidor, 30 dies. Si hi ha un
  USB configurat, també hi va. Administració veu la data de l'última còpia i un
  avís si falla. `lola-server restaura <fitxer>` la recupera. **[P]**
- **Instal·lar i actualitzar el servidor:** un paquet `.deb` amb el servei inclòs.
  S'actualitza instal·lant el paquet nou, per USB o amb internet puntual. Abans
  de migrar fa una còpia, i si l'arrencada falla es torna al paquet anterior amb
  aquella còpia. Obrir el restaurant cada dia no demana tocar el mini PC. **[P]**
- **Hora:** mana la del servidor. Si difereix més de 2 minuts de la del mòbil,
  administració ho veu.

## 12. Errors

- Cap error queda amagat: si una comanda no surt, hi ha avís fix fins que es resol.
- Els errors del protocol tenen un codi estable i un text traduït.
- Si el servidor no pot escriure (disc ple), refusa la comanda i ho diu; mai
  respon "enviada".
- Una base de dades més nova que el programa no s'obre, perquè no es faci malbé.
- Registres locals al mini PC, sense contrasenyes, PIN ni claus.

## 13. Rendiment

| Mesura | Límit |
|---|---|
| Resposta visual a un toc | 100 ms, sense esperar la xarxa |
| D'enviar a sortir a cuina (p95, wifi normal) | 1 s |
| Obrir l'app fins a veure les taules | 2 s en un mòbil de gamma mitjana |
| Reconnectar i posar-se al dia | 3 s |

Càrrega de prova: 35 taules, 20 dispositius i 300 articles.

## 14. Proves

- **`domain`:** cada regla de les seccions 7 i 8 té proves. Amb `proptest`: les
  parts sempre sumen el total, i cap ordre d'accions perd o duplica una unitat.
- **Sincronització:** servidor real i diversos clients amb una xarxa que talla,
  repeteix i retarda. Al final, tots veuen el mateix.
- **Servidor:** permisos de cada rol, codis caducats i apagada a mitja escriptura.
- **Android:** proves JVM dels controladors, i proves Compose dels fluxos de
  prendre comanda, marxar i cobrar.
- **Al local:** dos cambrers, un servei fluix i el paper com a reserva.

## 15. Ordre de construcció

Cada pas acaba amb una cosa que es pot provar en un mòbil de veritat.

1. **Connexió:** servidor mínim, vincular amb QR, i mòbil connectat per wifi
   sense internet. És el risc més gran.
2. **Comanda senzilla:** taules, carta fixa, begudes i plats, cuina i barra, cua
   sense wifi.
3. **Seccions:** arrossegar, espera, marxar, desfer, preparat i portat.
4. **Carta real:** administració, variacions, components, esgotats i especials.
5. **Al·lèrgens i menú del dia.**
6. **Compte i cobrament.**
7. **Posada en marxa:** còpies, actualitzacions, rendiment i prova al local.

## 16. Què queda per a qui ho construeixi

Biblioteques concretes no esmentades, esquema exacte de les taules, forma dels
missatges, divisió en fitxers, noms interns i animacions. Els components visuals
són els de Material 3; a mida només la graella de taules i articles, i
l'arrossegament entre seccions.

## 17. Taules: moure i barra **[P]**

1. **Moure:** una taula sencera es pot passar a una altra de lliure. Ajuntar
   taules i moure plats solts entre taules queda per a més endavant.
2. **Barra:** hi ha una taula "Barra" per a clients sense taula. El cambrer i la
   barra hi apunten i cobren. És l'únic lloc on la barra pren comandes.

## 18. Pendent de fora

1. La gestoria: el cobrament necessita complir Verifactu? (secció 8)
2. Registre de desenvolupador de Google abans d'estrenar (secció 10).
3. Quins mòbils porten els cambrers, per confirmar Android 10 o superior.
4. La carta, els preus i els al·lèrgens de veritat. Els del llenç són d'exemple.

## Fonts

- [Permís de xarxa local d'Android](https://developer.android.com/privacy-and-security/local-network-permission)
- [Verificació de desenvolupadors d'Android](https://developer.android.com/developer-verification/guides)
- [Ajornament de Verifactu, ECIJA](https://www.ecija.com/actualidad-insights/aplazamiento-de-sif-verifactu/)
- [Possible nou ajornament, Diario de León](https://www.diariodeleon.es/economia/261006/2099460/hacienda-retrasa-verifactu-octubre-2027-hacerlo-coincidir-factura-electronica.html)
