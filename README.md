# Lola

Comandes de restaurant: sala, terrassa, cuina i barra.
Primer Android.
Tot en xarxa local, sense internet.

## Estat

L'app d'Android i el servidor del mini PC estan fets. Falta provar-ho al local.

## Guies

- [Instal·lar Lola](docs/instalar.md): mini PC, encaminador, dispositius, carta i
  actualitzacions.
- [Fer servir Lola](docs/us.md): el dia a dia i recuperar una còpia.
- [La primera prova al local](docs/prova-al-local.md): llista abans d'estrenar.

## Com compilar

Cal [mise](https://mise.jdx.dev).

```sh
mise install
mise run test                 # proves
mise run mobile:android-app   # APK de depuració i proves JVM
```

## Llicència

[MPL-2.0](LICENSE).
