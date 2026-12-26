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

## Prendre una comanda

1. Toqueu la taula i **«Afegir»**.
2. Toqueu els articles. Si en manteniu un premut, podeu triar variacions i posar
   una nota. **«Comanda especial»** serveix per al que no és a la carta.
3. **«Revisar»**: mireu-ho tot, trieu **«Per torns»** o **«Tot junt»**, i
   **«Enviar»**.
4. Si el client té al·lèrgies, apunteu-les abans d'enviar, amb el botó del
   triangle (**«Al·lèrgies»**). Cuina les veu a la comanda.

A la taula, **«Marxar»** fa preparar el torn següent. Quan porteu un plat, marqueu
**«Portat»**. **«Canviar de taula»** passa la taula sencera a una altra de lliure.

Una comanda no enviada es veu com a **«No enviada»**: cuina encara no la té.

## Cuina i barra

- Toqueu una línia quan la comenceu (**«Preparant»**) i quan estigui (**«Llest»**).
  **«Tot preparat»** acaba la comanda sencera.
- Si s'anul·la o canvia un plat ja enviat, surt un avís: toqueu **«Vist»**.
- Quan s'acaba alguna cosa: en un mòbil toqueu **«Esgotat»** a dalt. En una
  tauleta toqueu el «+» al costat d'**«Esgotat»**. Cap cambrer no en podrà demanar
  més fins que ho reposeu amb **«Reposar»**.
- La barra pren comandes de la taula Barra amb **«Comanda per a la barra»**. A
  **«Pendents de cobrar»** pot cobrar els comptes, amb **«Compte»**.

Per canviar el que fa un dispositiu, **«Canviar de rol»**.

## Cobrar

1. A la taula, **«Compte»**.
2. Trieu **«Parts iguals»** o **«Per articles»**, i apunteu el que paga cadascú.
3. Quan tot estigui cobrat, **«Tancar la taula»** i **«Sí, tanca»**.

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

Passats 15 minuts sense fer-hi res, l'app demana el **«PIN d'encarregat»**.
**Aquesta versió no té cap pantalla per posar aquest PIN.** Per tornar a entrar:

1. Als ajustos d'Android, **esborreu les dades** de Lola al dispositiu
   d'administració.
2. Al mini PC, feu un QR nou:

```sh
sudo lola-vincula-admin
```

3. Obriu Lola i escanegeu-lo.
4. A **«Aparells»**, toqueu **«Desvincular»** a l'entrada antiga.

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

No cal fer res més: el servidor ja torna a estar engegat. Lola guarda també una
còpia de com estava abans, amb el nom `before-restore-…`, per si us heu equivocat.
