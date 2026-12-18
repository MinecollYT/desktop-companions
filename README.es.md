<p align="center"><img src="docs/icons/icon.png" width="96" alt="Logo de Desktop Companions: un gato naranja de píxeles tumbado sobre un monitor"></p>

<h1 align="center">Desktop Companions</h1>

<p align="center"><b>Pequeños animales de píxeles para Windows que viven en tu barra de tareas y en los bordes superiores de tus ventanas.</b><br>
Escrito en Rust. Dos exe pequeños, sin runtime, sin cuenta, nada que configurar.</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64-e8833a" alt="Windows 11 x64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Desktop%20Companions%20License%201.0-e8833a" alt="Licencia: Desktop Companions License 1.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a></p>

<p align="center"><img src="docs/screenshots/hero.png" alt="Ocho animales de píxeles con accesorios sobre un fondo liso: un pato con sombrero de copa, un pingüino con gorro de fiesta y gafas, una rana con corona, un gato con gafas de sol, Claude y un cangrejo con gorra caminan por la barra de tareas, un alienígena con aureola y un slime con sombrero de mago están sobre una ventana oscura"></p>

<div align="center">

### Descarga

**[DesktopCompanions-Setup.exe de la última versión](https://github.com/MinecollYT/desktop-companions/releases/latest)** · Windows 11 x64 · se instala por usuario, sin permisos de administrador

</div>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2,5 MB</h3>de memoria privada<br><sub>un compañero caminando</sub></td>
    <td align="center" width="25%"><h3>~0,5 %</h3>de un núcleo de CPU<br><sub>un compañero caminando, 3,7 % con 50</sub></td>
    <td align="center" width="25%"><h3>1</h3>hilo<br><sub>sin GPU, sin framework de interfaz en el proceso de los animales</sub></td>
    <td align="center" width="25%"><h3>0</h3>cuentas ni seguimiento<br><sub>la configuración y la partida se quedan en tu PC</sub></td>
  </tr>
</table>

## Por qué Desktop Companions

- **Usan el escritorio que ya tienes.** Los animales caminan por la barra de tareas y por los
  bordes superiores de las ventanas abiertas, trepan por los lados, cuelgan del techo y se caen
  cuando mueves una ventana.
- **Siguen siendo pequeños.** Un compañero necesita unos 2,5 MB de memoria privada y medio por
  ciento de un núcleo mientras camina. Si nada se mueve, no se dibuja nada. Las cifras están en
  [Rendimiento](#rendimiento).
- **No miran lo que escribes.** Para reaccionar al teclado solo se consulta a Windows la hora de
  la última entrada. No hay ningún hook de teclado. Consulta [Privacidad](#privacidad).
- **Puedes apagarlo todo.** Cada comportamiento tiene su propio interruptor en los ajustes, desde
  las huellas hasta el robo del cursor.

## Funciones

<p align="center"><img src="docs/animations/walk.gif" alt="Animación: pato, gato, cangrejo, rana, pingüino, slime, alienígena y Claude caminan de izquierda a derecha sobre una barra oscura"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/window-edge.png" alt="Un alienígena con aureola y un slime con sombrero de mago están sobre el borde superior de una ventana oscura, con huellas y un rastro de baba detrás"><br><b>Bordes de ventana</b><br>Cada borde superior visible de una ventana es suelo. Las partes tapadas de una ventana se ignoran.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/accessories.png" alt="Un gato con gafas de sol y bufanda, un cangrejo con gorra azul y Claude con gafas de píxeles en la barra de tareas, con pequeños corazones sobre el cangrejo y Claude"><br><b>Accesorios</b><br>16 sombreros, gafas y más. Cada uno le queda bien a cualquier animal y tiene su propia vista frontal, lateral y trasera.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/footprints.png" alt="Un pato camina a la izquierda por la barra de tareas, un pingüino con gorro de fiesta está junto a una pelota roja, con huellas grises a lo largo del borde detrás de ellos"><br><b>Huellas</b><br>Cada animal deja sus propias pisadas y partículas. Se desvanecen en unos segundos.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/context-menu.png" alt="Menú de clic derecho de un compañero: Acariciar, Dar de comer, Accesorios, Iniciar modo concentración, Activar sonido, Quitar este compañero, Ajustes, Salir"><br><b>Menú de clic derecho</b><br>Acariciar, dar de comer, vestir o quitar a un solo compañero.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-pets.png" alt="Ventana de ajustes en estilo retro de 8 bits, pestaña Mascotas: ocho tarjetas de animales y una cantidad de 1 a 5 por animal"><br><b>Elige tu pandilla</b><br>Elige los animales y cuántos de cada uno.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-wardrobe.png" alt="Ajustes, pestaña Armario para el pato: 16 accesorios con bordes de colores según la rareza, sombrero de copa y pajarita marcados como puestos, monóculo, mochila y aura arcoíris bloqueados"><br><b>Armario</b><br>Viste a cada compañero. El color del borde indica la rareza; los objetos bloqueados salen de los regalos.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-behavior.png" alt="Ajustes, pestaña Comportamiento: interruptores de activado y desactivado para movimiento, humor, ratón y caos"><br><b>Comportamiento</b><br>Un interruptor por comportamiento: movimiento, humor, ratón y caos.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/animals.png" alt="Los ocho animales en fila, vista frontal, una vez sin nada y otra con sombrero de copa y gafas"><br><b>Nueve animales</b><br>Alienígena, pato, cangrejo, Claude, gato, Garfield, rana, pingüino y slime, pixel art de 32x32 dibujado para este proyecto.</td>
  </tr>
</table>

## Todas las funciones

**Animales**

- Nueve animales: alienígena, pato, cangrejo, Claude, gato, Garfield (un gato atigrado pelirrojo y
  regordete basado en un gato real), rana, pingüino y slime. Pixel art original de 32x32, escalado
  en pasos enteros para que los píxeles se vean nítidos. 17 animaciones cada uno, vista frontal,
  lateral y trasera.
- Variantes de color: seis por animal (siete para el gato; Garfield tiene un único aspecto fijo), una al azar para cada compañero
  nuevo, cambiable por compañero en el Armario. Además cada compañero tiene un tono un poco
  distinto (se puede desactivar).
- Hasta 100 compañeros a la vez, en cualquier combinación. Se notan entre sí y se encuentran.
- El tamaño se puede cambiar en los ajustes.

**Movimiento** (cada uno se puede desactivar)

- Caminar por la barra de tareas y por los bordes superiores de las ventanas, sentarse y dormir allí.
- Trepar por los bordes de ventanas y de pantalla, caminar por el techo.
- Gravedad: un compañero cae cuando se mueve, minimiza o cierra su ventana, y después de que lo lances.
- Varios monitores, también con DPI mezclado, coordenadas negativas y monitores conectados o desconectados.
- Se oculta mientras hay un juego o un vídeo a pantalla completa.
- Saltan a los bordes de ventana a su alcance. El gato, la rana y el alien saltan mejor, Garfield
  casi nunca, el pato y el pingüino solo aletean hasta bordes bajos. El slime trepa por todos los
  bordes de la pantalla y cruza el techo boca abajo; el gato y el cangrejo trepan por los lados de
  las ventanas, el pato y el pingüino nunca trepan.

**Comportamiento** (cada uno se puede desactivar)

- Reacciona cuando escribes y se duerme cuando no estás.
- Se entretiene solo: juega, juega con juguetes o se sienta en un borde de espaldas a ti y mira la
  pantalla.
- Persigue el cursor del ratón.
- Se enfurruña cuando le quitas su juguete.
- Personalidades: cada animal tiene su carácter. Los gatos roban el cursor y duermen mucho, Garfield
  es el que más duerme y come, el pato sigue a los demás, el pingüino se acurruca, Claude lee mucho y
  nunca roba el cursor, el slime se queda pegado a las paredes. Desactivado, todos se comportan igual.
- Siestas de vez en cuando, no solo cuando no estás. Los gatos más que nadie, Garfield sobre todo.
  Un clic los despierta.
- Acciones propias: los gatos se acicalan, amasan y tiran la decoración de los bordes de ventana,
  Garfield se mete en una caja de cartón y se pone panza arriba, el pato camina en fila y chapotea en
  un charco, el pingüino se desliza sobre la barriga, la rana salta y caza moscas, el cangrejo se
  entierra y lleva una concha, el alien se teletransporta y se lleva notas con un rayo tractor,
  Claude piensa, el slime gotea del techo y se come notas adhesivas.

**Ratón** (cada uno se puede desactivar)

- Haz clic en un compañero para acariciarlo. Solo pasar el ratón por encima no hace nada.
- Dale de comer desde el menú de clic derecho (la comida se compra en la tienda).
- Levántalo y lánzalo.
- Si haces clic demasiadas veces se molesta (3 clics en 2 s) y luego muerde (5 clics en 2 s,
  ajustable). También puede robarte el cursor un momento.
- Menú de clic derecho en cada compañero.

**Caos** (cada uno se puede desactivar)

- Huellas y partículas que se desvanecen, distintas para cada animal.
- Trae imágenes de una carpeta que elijas al escritorio.
- Trae notas adhesivas con frases; puedes escribir las tuyas.
- Arrastra otras ventanas un poco. Desactivado por defecto.
- Claude trae mensajes de error falsos e inofensivos con su propio estilo de píxeles. Un clic los cierra.

**Coleccionismo**

- Un regalo con temporizador (por defecto cada 60 minutos) con seis rarezas, de Común a Exótico.
- Los duplicados se convierten en monedas. Con las monedas compras comida, juguetes y decoración
  en la tienda. Todo se queda en local y no se puede intercambiar.
- 16 accesorios, comida, juguetes y decoración como una bola de nieve, una planta y una lámpara
  de lava con las que juegan los compañeros.
- 15 logros locales.

**Sonido y concentración**

- Sonidos por animal, volumen y silencio.
- Modo concentración con temporizador: los compañeros se quedan quietos, sin bromas, sin sonidos,
  sin perseguir el cursor.
- Alarmas y recordatorios repetidos.

**Control**

- Icono en la bandeja con menú, inicio con Windows (opcional), mantener Esc para salir.
- Alemán e inglés, intercambiables, todos los textos en archivos.
- Mods: animales, accesorios, objetos, logros y textos propios. Consulta [Mods](#mods).
- Actualización automática firmada (se puede desactivar). Consulta [Privacidad](#privacidad).

## Controles

| Acción | Qué pasa |
|---|---|
| Clic izquierdo en un compañero | Acariciarlo. Varios clics rápidos lo molestan. |
| Arrastrar un compañero | Levantarlo. Si sueltas en movimiento, lo lanzas. |
| Clic derecho en un compañero | Menú: acariciar, dar de comer, accesorios, modo concentración, silenciar, quitar este compañero, ajustes, salir |
| Clic derecho en el icono de la bandeja | Menú: añadir compañero, quitar compañero, pausar, modo concentración, silenciar, ajustes, salir |
| Doble clic en el icono de la bandeja | Abrir los ajustes |
| Mantener Esc (2 s por defecto) | Salir. El tiempo se puede cambiar o poner en 0 para desactivarlo. |

## Ajustes

`companions-settings.exe` se abre desde el menú de la bandeja. Es un proceso aparte, así que solo
usa memoria mientras la ventana está abierta. Cada cambio se guarda al instante y los compañeros
lo aplican sin reiniciar.

| Pestaña | Contenido |
|---|---|
| Mascotas | Animales y cuántos de cada uno, tamaño, ligera variación de color por compañero |
| Armario | Color y accesorios por compañero, tienda de comida, juguetes y decoración |
| Comportamiento | Interruptores de movimiento, humor, ratón y caos, carpeta de imágenes, textos propios de las notas adhesivas |
| Concentración | Temporizador de concentración, alarmas, recordatorios |
| Sonido | Sonidos de los animales, volumen |
| Sistema | Iniciar con Windows, ocultar en pantalla completa, todos los monitores, tiempo de Esc, carpeta de mods |
| Logros | Progreso |

Todos los archivos están en `%APPDATA%\DesktopCompanions`:

| Archivo | Contenido |
|---|---|
| `config.toml` | Ajustes |
| `save.toml` | Monedas, objetos, logros, estadísticas |
| `mods\` | Mods |
| `memes\` | Carpeta de imágenes por defecto |

Define la variable de entorno `DESKTOP_COMPANIONS_DIR` para usar otra carpeta, por ejemplo para
una instalación portátil.

## Mods

Los mods están permitidos. Se cargan desde la carpeta de mods y no cambian el programa en sí.

Un mod es una carpeta dentro de `%APPDATA%\DesktopCompanions\mods\` con un `mod.toml`. Usa el mismo
formato que las definiciones integradas en [crates/core/builtin/builtin.toml](crates/core/builtin/builtin.toml):

- `[[animal]]`: una hoja de sprites (PNG, fotogramas de 32x32, una fila por animación), puntos de
  anclaje para accesorios, sonidos y huellas.
- `[[animal.variant]]`: variantes de color de un animal, una tabla de color de origen a color
  de destino para la hoja de sprites, las huellas y las partículas. Los nombres van en
  `lang/*.toml` como `variant.<animal>.<id>`.
- `[[item]]`: accesorios (ranura cabeza, ojos, cuello o cuerpo), comida, juguetes y decoración, con
  rareza y precio.
- `[[achievement]]`: una estadística y un umbral.
- `[animal.traits]`: carácter y habilidades de un animal (pesos, duración de la siesta, altura de
  salto, trepar, acciones propias). Los valores fuera de rango se limitan.
- `lang/en.toml` y `lang/de.toml`: nombres y textos. Una lista `notes = [ ... ]` añade tus propias
  notas adhesivas. El botón Textos de la pestaña Comportamiento crea ese archivo por ti.

Una entrada con el mismo ID que una integrada la reemplaza. Las rutas dentro de un mod son
relativas a la carpeta del mod. Los archivos de mod dañados se omiten; el resto se carga igualmente.

## Privacidad

Desktop Companions no tiene cuentas, ni telemetría, ni anuncios. La configuración, la partida y
los mods se quedan en la carpeta de la aplicación en tu PC.

**Búsqueda de actualizaciones:** la aplicación pregunta a GitHub si hay una versión más nueva. Es
la única conexión de red que hace.

- **Cuándo:** 60 s después de iniciar y luego cada 24 h.
- **Adónde:** `api.github.com` para la comprobación. Cuando instalas una actualización, la descarga
  también viene de `github.com` y del servidor de descargas de GitHub (`*.githubusercontent.com`).
- **Qué se envía:** solo el User-Agent `desktop-companions/<versión>`. Ni datos de usuario, ni IDs,
  ni ajustes, ni telemetría. GitHub ve tu dirección IP como en cualquier petición web, consulta la
  [Declaración de privacidad de GitHub](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).
- **Firmada:** cada actualización está firmada con ed25519 y se verifica antes de instalarse:
  firma, SHA-256 y una versión más alta que la instalada.
- **Desactivarla:** Settings > System > Updates > "Check for updates" desactivado. Entonces la
  aplicación no abre ninguna conexión de red por sí sola; solo el botón "Check now" sigue
  preguntando a GitHub cuando lo pulsas.
- **Registro:** el último resultado se guarda localmente en `%LOCALAPPDATA%\DesktopCompanions\update.log`.

Lo que el programa lee y hace, comprobado contra el código:

- **Escribir:** solo `GetLastInputInfo`, que indica la hora de la última entrada de teclado o
  ratón, no qué tecla. No hay ningún hook de teclado y no se registra nada.
- **Esc para salir:** `GetAsyncKeyState` consulta únicamente la tecla Esc.
- **Ratón:** se lee la posición del cursor para acariciar, arrastrar y perseguir. El robo del
  cursor lo mueve con `SetCursorPos`.
- **Ventanas:** posición y tamaño de las ventanas visibles, para saber dónde pueden estar los
  compañeros. No se leen los títulos de las ventanas. Solo "arrastrar ventanas" mueve otras
  ventanas, y está desactivado por defecto.
- **Imágenes:** se leen solo de la carpeta que elijas (o de la carpeta `memes`).
- **Iniciar con Windows:** escribe un valor en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  solo cuando lo activas, y lo elimina cuando lo desactivas.

## Rendimiento

Compilación release, Windows 11, 2560x1440, 60 s por prueba, sonido silenciado:

| | |
|---|---|
| 1 compañero caminando | **2,5 MB** de memoria privada, **0,49 %** de un núcleo, 1 hilo |
| 1 compañero quieto | **2,4 MB**, **0,26 %** |
| 10 compañeros | **6,7 MB**, **2,66 %** |
| 50 compañeros | **8,8 MB**, **3,70 %** |
| 100 compañeros | **10,8 MB**, **8,65 %** |
| Ventana de ajustes | ~54 MB mientras está abierta, **0** al cerrarla (proceso aparte) |
| `companions.exe` | **2,2 MB**, sprites y sonidos incluidos |

Cómo: los animales son ventanas en capas de Win32 dibujadas en la CPU, sin contexto de GPU ni
framework de interfaz. No se redibuja nada mientras no cambie nada, los cambios de ventana llegan
por hooks de eventos en lugar de sondeo, todos los movimientos de ventana de un fotograma salen en
un solo lote y los compañeros en reposo solo se actualizan en su siguiente fotograma de animación.

Todas las cifras y cómo se midieron: [docs/benchmarks.md](docs/benchmarks.md) (en inglés).

## Instalación

Requiere Windows 11 x64. Windows 10 x64 debería funcionar, pero no se ha probado.

Descarga `DesktopCompanions-Setup-<version>.exe` desde la página de [Releases](https://github.com/MinecollYT/desktop-companions/releases) y ejecútalo. Se
instala por usuario en `%LOCALAPPDATA%\Programs\Desktop Companions` sin permisos de administrador
(la carpeta se puede cambiar). Opciones: iniciar con Windows, acceso directo en el escritorio. Las
actualizaciones se instalan solas (ver [Privacidad](#privacidad)).

Para desinstalar: Configuración de Windows > Aplicaciones > Aplicaciones instaladas > Desktop
Companions > Desinstalar. Tus ajustes y tu partida se conservan, salvo que confirmes borrarlos.

El instalador aún no tiene firma Authenticode, así que SmartScreen avisa en la primera descarga.
Comprueba en su lugar la firma de la versión como se describe en [docs/releasing.md](docs/releasing.md#verifying-a-download-yourself).

## Estado y limitaciones conocidas

- Solo Windows.
- Valores como el tiempo de desvanecimiento de las huellas, la velocidad al caminar o las
  probabilidades de los regalos solo están en `config.toml`, no en la ventana de ajustes.

## Compilar desde el código fuente

Necesitas Windows, la toolchain estable de Rust y las MSVC Build Tools con un SDK de Windows.
Compilar para uso propio está permitido. Pasar compilaciones o versiones modificadas a otras
personas no está permitido (consulta [Licencia](#licencia)).

```
cargo build --release
cargo test
```

Los exe quedan en `target\release\`. Con `DESKTOP_COMPANIONS_PROF=1` el programa escribe tiempos
por fase en `prof.log`, en la carpeta de la aplicación.

## Créditos

Construido con [GPUI](https://www.gpui.rs/) (ventana de ajustes), [windows-rs](https://github.com/microsoft/windows-rs),
[png](https://github.com/image-rs/image-png), [image](https://github.com/image-rs/image),
[serde](https://serde.rs/) y [toml](https://github.com/toml-rs/toml).

- Fuentes: [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans) y
  [Silkscreen](https://github.com/googlefonts/silkscreen), SIL Open Font License 1.1
  ([crates/settings/assets/fonts](crates/settings/assets/fonts)).
- Sonidos: muestras CC0 de [Kenney](https://kenney.nl/) y [Freesound](https://freesound.org/),
  cada fuente figura en [assets/sounds/CREDITS.md](assets/sounds/CREDITS.md).
- Animales, accesorios y objetos: dibujados para este proyecto.

## Licencia

[Desktop Companions License 1.0](LICENSE), basada en la PolyForm Strict License 1.0.0, pero no es
una licencia PolyForm. Vale el texto en inglés de [LICENSE](LICENSE); esto es solo un resumen:

- **Permitido:** usarlo para cualquier fin, también en el trabajo y en empresas. Cargar tus propios mods.
- **No permitido:** venderlo o pedir algo a cambio, también en paquetes o tras un muro de pago.
  Modificarlo o crear obras derivadas. Pasarlo a otros de cualquier forma, también gratis o dentro
  de una empresa. Todo el mundo lo descarga desde esta página de GitHub; compartir el enlace está bien.

Las fuentes mantienen su SIL Open Font License 1.1 y los sonidos su licencia CC0.

## Aviso sobre IA

Desktop Companions está hecho con Claude, pero probado por un humano normal :)
