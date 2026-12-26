# Instal·lar Lola

Guia per posar Lola en marxa al local, pas a pas. No cal saber d'informàtica,
però cal anar a poc a poc i copiar cada ordre tal com està escrita.

Després d'instal·lar, llegiu [com es fa servir](us.md) i feu
[la prova al local](prova-al-local.md) abans del primer servei de veritat.

## Què cal tenir

- Un mini PC (processador Intel o AMD) que es quedi sempre al local, amb pantalla
  i teclat per a la instal·lació.
- L'encaminador (router) del local i un cable de xarxa.
- Els mòbils dels cambrers i les tauletes de cuina i barra, amb Android 10 o
  superior.
- Una memòria USB amb els fitxers de Lola: `lola-server_<versió>_amd64.deb` i
  `lola-<versió>.apk`. Encara no es publiquen enlloc: us els dona qui manté Lola.
- Recomanat: una segona memòria USB, per a les còpies de seguretat.

**Durant el servei no cal internet.** En pot caldre només per baixar i
instal·lar Ubuntu.

A les ordres, allò que hi ha entre `<` i `>` l'heu de canviar pel vostre valor,
sense els signes. Quan l'ordre comença per `sudo`, demana la contrasenya del mini
PC.

## 1. L'encaminador

1. Connecteu el mini PC a l'encaminador **amb cable**.
2. Creeu un wifi només per al personal, separat del dels clients, amb
   contrasenya.
3. Comproveu que l'«aïllament de clients» (o *AP isolation*) està **desactivat**
   en aquest wifi: els mòbils han de poder parlar amb el mini PC.
4. Més endavant (pas 3), doneu al mini PC una adreça fixa.

## 2. El mini PC

1. En un altre ordinador, baixeu *Ubuntu Server 24.04 LTS* i graveu-lo en una
   memòria USB seguint les instruccions del web d'Ubuntu.
2. Arrenqueu el mini PC des d'aquesta memòria i instal·leu Ubuntu: xarxa per
   cable, tot el disc, i un nom d'usuari i una contrasenya que guardeu en un lloc
   segur.
3. A la configuració d'arrencada del mini PC (BIOS), activeu que **s'engegui sol
   quan torna la llum**, si hi surt.
4. Poseu el rellotge a l'hora d'aquí. La còpia de cada nit es fa a les 5 del
   matí d'aquest rellotge:

```sh
sudo timedatectl set-timezone Europe/Madrid
timedatectl
```

Ha de sortir-hi:

```text
Time zone: Europe/Madrid <i la diferència amb l'hora universal>
```

Sense internet el rellotge es pot anar desviant. Mireu l'hora de tant en tant
amb `timedatectl`. L'hora del mini PC és la que mana a Lola.

## 3. Instal·lar el servidor

Endolleu la memòria USB amb els fitxers i mireu quin nom li ha posat el mini PC.
És la línia amb la mida de la vostra memòria, per exemple `sdb1`:

```sh
lsblk
```

Copieu els fitxers al mini PC i traieu la memòria:

```sh
sudo mount /dev/<disc> /mnt
cp /mnt/lola-server_<versió>_amd64.deb .
cp /mnt/lola-<versió>.apk .
sudo umount /mnt
```

Instal·leu el servidor:

```sh
sudo apt-get install ./lola-server_<versió>_amd64.deb
```

Comproveu que funciona. S'engega sol cada cop que s'engega el mini PC:

```sh
systemctl status lola-server
lola-server --version
```

```text
Active: active (running) <des de quan>
lola-server <versió>
```

Ara mireu l'adreça del mini PC (la línia que diu `UP`, per exemple `192.168.1.20`):

```sh
ip -4 -brief address
```

A la configuració de l'encaminador, **reserveu aquesta adreça** per al mini PC
(sol dir-se «reserva DHCP» o «adreça fixa»). Si mai canvia, l'app torna a buscar
el mini PC sola, però és millor que no canviï.

## 4. Còpies de seguretat a una memòria USB

El mini PC fa una còpia cada nit i cada cop que s'atura el servidor, i les guarda
30 dies. Amb una memòria USB, a més, en teniu una fora del mini PC. Feu-ho ara,
abans de vincular cap dispositiu: reinicia el servidor, i cada reinici tanca
l'accés a Administració. Si no teniu cap memòria, passeu al pas 5.

1. En un ordinador, formateu la memòria en FAT32 amb el nom `LOLA`.
2. Endolleu-la al mini PC, on es quedarà, i feu:

```sh
sudo mkdir -p /media/lola-backups
echo 'LABEL=LOLA /media/lola-backups vfat defaults,nofail,uid=lola,gid=lola,umask=077 0 0' | sudo tee -a /etc/fstab
sudo mount /media/lola-backups
sudo sed -i 's|^LOLA_ARGS=.*|LOLA_ARGS="--usb /media/lola-backups"|' /etc/default/lola-server
sudo systemctl restart lola-server
```

3. Reinicieu el servidor un cop més (en aturar-se fa una còpia) i comproveu que hi
   ha un fitxer `lola-…db` a la memòria:

```sh
sudo systemctl restart lola-server
sudo ls /media/lola-backups
```

Més endavant, al dispositiu d'administració, a **«Aparells»**, la targeta
**«Còpia de seguretat»** diu quan s'ha fet l'última. Si avisa que ha fallat,
mireu que la memòria estigui endollada.

Per recuperar una còpia, vegeu [Recuperar una còpia](us.md#recuperar-una-còpia).

## 5. Instal·lar l'app als dispositius

1. Passeu `lola-<versió>.apk` al mòbil o a la tauleta (amb un cable USB, per
   exemple) i obriu-lo.
2. Android demanarà permís per instal·lar apps d'aquest origen: doneu-lo.
3. Obriu Lola. Ha de sortir **«Vincula aquest dispositiu»**. Android demana
   permís per a la càmera: accepteu.

L'app l'heu de posar a mà només el primer cop. Després s'actualitza des del mini
PC.

## 6. Vincular el primer dispositiu

El primer dispositiu és el d'administració. Trieu-ne un que es pugui quedar amb
aquest paper, amb la càmera a punt.

Al mini PC, amb el nom del wifi del personal entre les cometes:

```sh
sudo lola-vincula-admin --wifi "<nom del wifi>"
```

Us demanarà la contrasenya del wifi. Compte, que el que escriviu **es veu a la
pantalla**. Després surt un QR i, a sota:

```text
Scan it with the app, or type:
Address: <adreça del servidor>
Code: <codi>
Fingerprint: <empremta>
Good for one device, for 10 minutes.
```

El QR val 10 minuts i un sol dispositiu. Porta la contrasenya del wifi: que no el
vegi qui no toca.

**Amb la càmera:** a l'app, escanegeu el QR.

1. Si surt **«Cal permís per a la xarxa local»**, toqueu **«Donar permís»** i
   accepteu.
2. Si Android pregunta pel wifi, accepteu. En un mòbil amb Android 10, l'app
   ensenya el nom i la contrasenya: toqueu **«Obrir el wifi»**, connecteu-vos-hi
   i toqueu **«Ja hi estic connectat»**.
3. Quan surti **«Tot a punt»**, toqueu **«Començar»**.

**Sense càmera:** connecteu primer el dispositiu al wifi del personal. Toqueu
**«Escriure el codi»**. A **«Adreça del servidor»** copieu el que diu `Address`,
amb els dos punts i el número del final. Després escriviu el codi.

El wifi queda desat: si el QR caduca, en podeu fer un altre sense tornar a
escriure'l:

```sh
sudo lola-vincula-admin
```

### El PIN d'encarregat

L'accés a Administració que s'obre en vincular es tanca al cap de 15 minuts sense
fer-hi res, o si el servidor o el mini PC es reinicia. Per tornar-hi a entrar cal
el **«PIN d'encarregat»**: poseu-lo ara. Mentre no n'hi hagi, a Administració surt
un avís amb el botó **«Posar el PIN»**. Toqueu-lo, escriviu el **«PIN nou»** dues
vegades (de 4 a 8 xifres, que no siguin fàcils d'endevinar) i toqueu **«Desar»**.

Per canviar-lo més endavant: **«Aparells»** → **«PIN d'encarregat»**. Si no el
sabeu, seguiu
[Tornar a entrar a Administració](us.md#tornar-a-entrar-a-administració).

## 7. Carregar la carta i preparar el local

Al dispositiu d'administració:

1. **«Carta»** → **«Article»**: per a cada plat i beguda, poseu el **«Nom»**, el
   **«Preu (€)»** i on **«Surt a»**. Deseu amb **«Desar»**.
2. **Al·lèrgens**, a cada article: a **«Al·lèrgens»**, toqueu **«Canviar»**. Un
   toc vol dir que en conté. Dos tocs, traces. Tres, res. Acabeu amb **«Fet»**.
   Si no en té cap, toqueu **«No en té cap»**. Els que no heu mirat queden com a
   **«Sense revisar»**: no n'hi hauria de quedar cap.
3. **«Menú»**: ompliu els plats del menú del dia i els preus, i toqueu
   **«Activar per avui»**.
4. **«Taules»**: afegiu les taules de l'interior i de la terrassa. Si voleu cobrar
   clients sense taula, toqueu **«Afegir la taula Barra»**.
5. **«Equip»** → **«Afegir cambrer»**: nom i **«PIN nou»** de cada cambrer (de 4 a 8
   xifres, que no siguin fàcils d'endevinar).
6. **«Aparells»** → **«Wifi del local»**: comproveu que hi ha el wifi del personal.

## 8. Vincular la resta de dispositius

Al dispositiu d'administració, **«Aparells»** → **«Vincular dispositiu»**. Trieu
**«Què farà el dispositiu nou»** (**«Cambrer»**, **«Cuina»** o **«Barra»**) i
deixeu que l'altre dispositiu escanegi el QR. **«Codi nou»** en fa un altre si ha
caducat.

Cuina i barra poden ser una tauleta o un mòbil. Deixeu-los endollats i amb el
volum de les notificacions alt: la pantalla es queda encesa i sona amb cada
comanda.

## Actualitzar

Feu-ho amb el restaurant tancat. Primer el servidor, després els dispositius. No
salteu versions.

**Guardeu sempre el `.deb` i el `.apk` que teniu instal·lats.** Són el camí de
tornada.

Actualitzar reinicia el servidor, i això tanca l'accés a Administració: per
tornar a entrar-hi, vegeu
[Tornar a entrar a Administració](us.md#tornar-a-entrar-a-administració).

### El servidor

Endolleu la memòria USB amb els fitxers nous, mireu el nom amb `lsblk` i copieu:

```sh
sudo mount /dev/<disc> /mnt
cp /mnt/lola-server_<versió nova>_amd64.deb .
cp /mnt/lola-<versió nova>.apk .
sudo umount /mnt
```

Instal·leu el paquet nou. Si ha de canviar les dades, el servidor en fa abans una
còpia:

```sh
sudo apt-get install ./lola-server_<versió nova>_amd64.deb
```

Abans de tocar l'app, comproveu que el servidor nou funciona:

```sh
systemctl status lola-server
lola-server --version
```

```text
Active: active (running) <des de quan>
lola-server <versió nova>
```

Després, amb un mòbil al wifi del personal, obriu Lola: hi han de sortir les
taules (o **«Qui ets?»**, si no hi ha cap torn obert), sense l'avís **«Sense wifi. Continua: tot s'enviarà sol quan torni.»**.
**Si alguna cosa no va bé, no copieu l'app nova**: aneu a
[Tornar a la versió d'abans](#tornar-a-la-versió-dabans).

### L'app

Només quan el servidor nou funcioni.

Poseu el nou fitxer de l'app al mini PC:

```sh
sudo cp lola-<versió nova>.apk /usr/share/lola/apk/
```

A cada dispositiu surt **«Hi ha una versió nova»**. Toqueu **«Actualitza»**. El
primer cop Android demana permís: toqueu **«Obre els ajustos»**, activeu-lo,
torneu a Lola i confirmeu la instal·lació.

Només funciona si tots els `.apk` els ha signat qui manté Lola amb la mateixa
clau.

## Tornar a la versió d'abans

Feu-ho només si després d'actualitzar el servidor no va bé. Tot el que s'hagi
apuntat després de l'actualització es perd si les dades han canviat de format:
passeu abans els comptes oberts a paper.

1. Traieu l'app nova del mini PC, perquè el servidor deixi d'oferir-la. Feu-ho
   encara que no sapigueu si l'havíeu copiada:

```sh
sudo rm -f /usr/share/lola/apk/lola-<versió nova>.apk
```

2. Instal·leu el paquet anterior. La primera ordre és necessària si el servidor
   ha provat d'engegar massa vegades:

```sh
sudo systemctl reset-failed lola-server
sudo apt-get install --allow-downgrades ./lola-server_<versió antiga>_amd64.deb
```

3. Mireu el registre:

```sh
sudo journalctl -u lola-server -n 20
```

Si el servidor funciona, ja no cal fer els passos 4 i 5: passeu a
[Els dispositius que ja tenen l'app nova](#els-dispositius-que-ja-tenen-lapp-nova).
Si hi surt això, el número entre parèntesis és el `<schema>` que necessiteu:

```text
database version <número> is newer than this build (<schema>)
```

4. Busqueu la còpia més nova amb aquell número,
   `before-migration-<schema>-<data>.db`:

```sh
sudo ls /var/lib/lola/backups
```

5. Poseu-la. La primera ordre és necessària perquè el mini PC torni a engegar el
   servidor:

```sh
sudo systemctl reset-failed lola-server
sudo lola-restaura /var/lib/lola/backups/before-migration-<schema>-<data>.db
```

### Els dispositius que ja tenen l'app nova

Android no instal·la una app antiga damunt d'una de nova. Obriu Lola a cada
dispositiu, amb el wifi del personal. **Si hi surten les taules, les comandes
o «Qui ets?» (sense cap torn obert) i no l'avís de sota, no feu res**: l'app nova funciona amb el servidor d'abans.

Si en un dispositiu continua sortint **«Sense wifi. Continua: tot s'enviarà sol
quan torni.»** tot i tenir wifi, l'app nova no s'entén amb el servidor antic:

1. El que no s'ha enviat ja no es pot enviar: passeu a paper les taules que diuen
   **«No enviada»** o **«A mitges»**. Una taula que diu **«Per portar»** pot
   amagar una comanda a mitges: obriu-la, toqueu **«Afegir»** i mireu si el botó
   **«Revisar»** porta un número.
2. Als ajustos d'Android, **desinstal·leu** Lola.
3. Instal·leu `lola-<versió antiga>.apk` com al
   [pas 5](#5-installar-lapp-als-dispositius).
4. Torneu a vincular el dispositiu. El d'administració, com al
   [pas 6](#6-vincular-el-primer-dispositiu). Els altres, des del d'administració,
   com al [pas 8](#8-vincular-la-resta-de-dispositius); si ja no hi podeu entrar,
   seguiu abans
   [Tornar a entrar a Administració](us.md#tornar-a-entrar-a-administració).
5. A **«Aparells»**, traieu l'entrada antiga amb el botó de la paperera.
