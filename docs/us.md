# Fer servir Lola cada dia

Obrir el restaurant no demana tocar el mini PC: només ha d'estar engegat, igual
que l'encaminador. Els mòbils han d'estar al wifi del personal.

## Començar el torn (cambrer)

1. Obriu Lola. A **«Qui ets?»**, toqueu el vostre nom.
2. Escriviu **«El teu PIN»** i toqueu **«Entrar»**.

El primer cop Android demana permís per a les notificacions: accepteu.

Mentre dura el torn, Lola continua connectada amb la pantalla apagada. El mòbil
vibra quan hi ha alguna cosa **«Per portar»**.

Per passar el mòbil a un altre cambrer, toqueu el vostre nom a dalt.

En plegar, acabeu el torn: toqueu el vostre nom, **«Canviar de rol»** i
**«Acabar el torn»**, i confirmeu. Surt **«Qui ets?»** i qui agafa el mòbil entra
amb el seu nom. Si encara queda alguna cosa per enviar, l'app ho diu abans
d'acabar: no es perd i surt amb el vostre nom.

Si hi ha comandes a mitges, l'app diu quantes taules en tenen i no acaba el
torn: toqueu **«Anar a les taules»** i envieu-les o descarteu-les. Si no,
sortirien amb el nom de qui vingui després.

Sense wifi es pot acabar el torn, però l'app avisa: **«No hi ha connexió: no es
pot començar cap torn fins que torni el wifi.»**

## Prendre una comanda

1. Toqueu la taula i **«Afegir»**.
2. Toqueu els articles. Si en manteniu un premut, podeu triar variacions i posar
   una nota. **«Comanda especial»** serveix per al que no és a la carta.
3. Si el client té al·lèrgies, apunteu-les **abans d'enviar**, amb el botó del
   triangle (**«Al·lèrgies»**). Cuina les veu a la comanda.
4. **«Revisar»**: mireu-ho tot i toqueu **«Enviar»**. Si la comanda té plats de
   més d'un torn (per exemple primers i segons), abans d'enviar podeu triar
   **«Per torns»** o **«Tot junt»**.

A la taula, **«Marxar»** fa preparar el torn següent. Quan porteu un plat, marqueu
**«Portat»**. **«Canviar de taula»** passa la taula sencera a una altra de lliure.

Una comanda no enviada es veu com a **«No enviada»**: cuina encara no la té.

## Cuina i barra

- Toqueu una línia quan la comenceu (**«Preparant»**) i quan estigui (**«Llest»**).
  **«Tot preparat»** acaba la comanda sencera.
- Si s'anul·la o canvia un plat ja enviat, surt un avís: toqueu **«Vist»**.
- Quan s'acaba alguna cosa: en un mòbil toqueu **«Esgotat»** a dalt. En una
  tauleta toqueu el «+» al costat d'**«Esgotat»**. Cap cambrer no en podrà demanar
  més fins que ho reposeu. En una tauleta, amb **«Reposar»**, sota el nom de
  l'article. En un mòbil dret no hi ha aquest botó: toqueu **«Esgotat»** i després
  l'article, que diu **«Esgotat. Toca per reposar»**. Un mòbil ajagut mostra el
  mateix que una tauleta.
- La barra pren comandes de la taula Barra amb **«Comanda per a la barra»**. A
  **«Pendents de cobrar»** pot cobrar els comptes, amb **«Compte»**.

Per canviar el que fa un dispositiu, **«Canviar de rol»**.

## Cobrar

1. A la taula, **«Compte»**.
2. Trieu **«Parts iguals»** o **«Per articles»**, i apunteu el que paga cadascú.
3. Quan tot estigui cobrat, **«Tancar la taula»**. Si encara hi ha coses per
   portar o articles sense enviar, surt un avís: **«Sí, tanca»** la tanca
   igualment.

Lola només apunta què s'ha pagat. No mou diners.

**«Lola no emet tiquets ni factures.»** No serveix com a tiquet ni factura legal.
Els tiquets es fan a part, com fins ara. **Abans de cobrar amb Lola, pregunteu a
la gestoria** si compleix la normativa (Verifactu).

## Administració

Des del dispositiu d'administració:

- **«Menú»**: cada dia, ompliu el menú i toqueu **«Activar per avui»**.
  **«Copiar l'últim menú»** estalvia feina.
- **«Carta»**: canvieu preus, plats i al·lèrgens, i deseu amb **«Desar»**.
- **«Taules»** i **«Equip»**: afegiu o traieu taules i cambrers.
- **«Aparells»**: vinculeu o desvinculeu dispositius i mireu la
  **«Còpia de seguretat»**.

### Tornar a entrar a Administració

Passats 15 minuts sense fer-hi res, o quan el servidor o el mini PC es reinicia
(també en actualitzar o recuperar una còpia), l'app demana el
**«PIN d'encarregat»**. Escriviu-lo i toqueu **«Entrar»**.

Per canviar-lo: **«Aparells»** → **«PIN d'encarregat»**, escriviu el
**«PIN nou»** dues vegades (de 4 a 8 xifres) i toqueu **«Desar»**.

**Si no teniu el PIN** (no se n'ha posat mai o s'ha oblidat), no trieu cap altre
rol en aquest dispositiu i seguiu aquests passos.

Les comandes sense enviar o a mitges només són al mòbil, i en esborrar les dades
**es perden**. Si en aquest dispositiu s'hi han pres comandes com a
**«Cambrer»**, abans de res, amb el wifi encès, obriu Lola i mireu les taules:

- Cap no ha de dir **«No enviada»** ni **«Enviant»**. Espereu que s'enviïn.
- Les que diuen **«A mitges»**: envieu la comanda, o descarteu-la traient-ne tots
  els articles a **«Revisar»**, amb el botó «−».
- Les que diuen **«Per portar»** poden tenir també una comanda a mitges: obriu-les
  i toqueu **«Afegir»**. Si el botó **«Revisar»** porta un número, n'hi ha una.

Després, per tornar a entrar:

1. Als ajustos d'Android, **esborreu les dades** de Lola al dispositiu
   d'administració.
2. Al mini PC, feu un QR nou:

```sh
sudo lola-vincula-admin
```

3. Obriu Lola i escanegeu-lo.
4. A **«Aparells»**, busqueu l'entrada antiga: la d'aquest mateix aparell que no
   diu **«Aquest dispositiu»**. Toqueu-ne el botó de la paperera i confirmeu amb
   **«Desvincular»**.
5. Poseu un PIN nou: **«Aparells»** → **«PIN d'encarregat»**.

Les dades del restaurant són al mini PC i no es perden.

## Si alguna cosa falla

- **Sense wifi:** l'app diu **«Sense wifi. Continua: tot s'enviarà sol quan
  torni.»**. Podeu continuar prenent comandes, però aviseu cuina de paraula.
  Sense connexió no es pot cobrar.
- **Cuina o barra desconnectades:** l'app ho diu a dalt. Aviseu-les de paraula.
- **No funciona res:** mireu que el mini PC i l'encaminador estiguin engegats. Si
  cal, apagueu el mini PC amb el botó i engegueu-lo. Al mini PC, aquestes ordres
  reinicien el servidor i ensenyen què li passa:

```sh
sudo systemctl restart lola-server
sudo journalctl -u lola-server -n 20
```

- **Si no torna:** passeu a paper i aviseu qui manté Lola.

## Recuperar una còpia

Torna les dades a com eren quan es va fer la còpia: **tot el que s'hagi apuntat
després desapareix de Lola**. Feu-ho amb el restaurant tancat.

1. Mireu quines còpies hi ha al mini PC. El nom porta la data i l'hora, en hora
   universal:

```sh
sudo ls /var/lib/lola/backups
```

2. Poseu la que voleu. L'ordre atura el servidor, recupera la còpia i el torna a
   engegar:

```sh
sudo lola-restaura /var/lib/lola/backups/lola-<data>.db
```

Si la còpia és a la memòria USB:

```sh
sudo lola-restaura /media/lola-backups/lola-<data>.db
```

Ha de sortir:

```text
Restored. Start the server again.
```

El servidor ja torna a estar engegat. Els dispositius que es van vincular després
de fer la còpia que heu posat s'han de tornar a vincular. Lola guarda també una
còpia de com estava abans, amb el nom `before-restore-…`, per si us heu equivocat.
