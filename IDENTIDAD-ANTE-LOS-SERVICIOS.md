# Cómo presentar YA! Box ante cada servicio

Cuando inicias sesión en Google, Microsoft, Dropbox, Box y otros servicios desde YA! Box, la página
del servicio dice qué app pide permiso. Para que diga **«YA! Box»**, YA! Box necesita **sus propias
claves** en cada servicio: un *ID de cliente* (y casi siempre un *secreto*). Se consiguen gratis
registrando YA! Box **una sola vez** en la consola de cada servicio. Esta guía explica cómo, paso a
paso.

> Google ya no acepta las claves compartidas que traía el motor: **sin la clave propia de YA! Box,
> Google Drive, Google Fotos y Google Cloud Storage no se pueden conectar.** Los demás servicios
> funcionan sin ella, pero su página de inicio de sesión no dirá «YA! Box».

## Para que nadie tenga que poner claves (como CloudMounter o ExpanDrive)

CloudMounter, ExpanDrive y las demás apps comerciales no piden claves a quien las usa porque llevan
dentro **las suyas**: su empresa registró la app una vez en cada servicio (y, en Google, la hizo
verificar). YA! Box funciona igual: quien publica YA! Box (tú) registra YA! Box **una sola vez** en
cada servicio y pone las claves:

- en los **secretos del repositorio de GitHub** (los instaladores que crea GitHub las llevan dentro), y
- para las compilaciones en este ordenador, en `claves-servicios.env`, junto a `Cargo.toml` (copia
  `claves-servicios.env.ejemplo`; ese archivo no se sube a GitHub).

Con ellas dentro, el asistente ya no pide nada: se pulsa **Añadir nube**, se inicia sesión y la
página del servicio dice «YA! Box». Sin ellas, YA! Box no se presenta con el nombre de otra app:
pide la clave antes del primer inicio de sesión.

**Google:** mientras la app esté «en pruebas» en Google Cloud solo pueden entrar las cuentas que
añadas como usuarios de prueba (hasta 100) y Google avisa de que la app no está verificada. Para
abrirla a cualquiera, en **Google Auth Platform ▸ Público ▸ Publicar la app** y pide la verificación:
el permiso completo de Drive es «restringido» y Google pide una revisión de seguridad. Es el mismo
paso que dieron CloudMounter y ExpanDrive.

Los servicios que no abren el navegador (WebDAV, SFTP, FTP, Amazon S3 y compatibles, Backblaze B2,
MEGA, OpenStack Swift…) no necesitan registro: piden tu usuario y contraseña o tus claves de acceso,
y YA! Box se presenta con su nombre y su versión en cada petición («YA! Box/0.1.0»).

## Dónde se ponen las claves

Hay dos maneras; puedes usar las dos:

1. **En la app:** **Ayuda ▸ Identidad de YA! Box…** (o **Ajustes ▸ Identidad de YA! Box ante los
   servicios**). Cada servicio tiene su tarjeta con **Abrir consola**, la **dirección de vuelta** que
   hay que dar al registrarlo (con un botón **Copiar**) y los campos **ID de cliente** y **Secreto**.
   Se guardan en este equipo.
2. **En los instaladores que crea GitHub:** en la página del repositorio, **Settings ▸ Secrets and
   variables ▸ Actions ▸ New repository secret**, crea un secreto por clave con estos nombres (los
   que tengas). La compilación los mete dentro de YA! Box y todas las personas que lo instalen
   verán «YA! Box» sin hacer nada.

| Servicio | Secretos de GitHub |
| --- | --- |
| Google (Drive, Fotos, Cloud Storage) | `YABOX_GOOGLE_CLIENT_ID`, `YABOX_GOOGLE_CLIENT_SECRET` |
| Microsoft (OneDrive, SharePoint) | `YABOX_MICROSOFT_CLIENT_ID`, `YABOX_MICROSOFT_CLIENT_SECRET` |
| Dropbox | `YABOX_DROPBOX_CLIENT_ID`, `YABOX_DROPBOX_CLIENT_SECRET` |
| Box | `YABOX_BOX_CLIENT_ID`, `YABOX_BOX_CLIENT_SECRET` |
| pCloud | `YABOX_PCLOUD_CLIENT_ID`, `YABOX_PCLOUD_CLIENT_SECRET` |
| Yandex Disk | `YABOX_YANDEX_CLIENT_ID`, `YABOX_YANDEX_CLIENT_SECRET` |
| Zoho WorkDrive | `YABOX_ZOHO_CLIENT_ID`, `YABOX_ZOHO_CLIENT_SECRET` |

Las claves que pones en la app tienen preferencia sobre las de la compilación. Los discos ya
conectados siguen con la clave con la que se conectaron: para pasarlos a la nueva, selecciónalos y
usa **Discos ▸ Volver a iniciar sesión**.

> Las apps de escritorio no pueden guardar un secreto de verdad (cualquiera podría leerlo dentro del
> programa); los servicios lo saben y por eso piden además tu permiso en el navegador cada vez.
> Aun así, no publiques las claves en el código: usa los secretos de GitHub.

## La dirección de vuelta

Al terminar de iniciar sesión, el servicio devuelve el permiso a YA! Box en tu propio equipo. Cada
servicio debe tener registrada exactamente esta dirección (escríbela tal cual, con la barra final):

| Servicio | Dirección de vuelta |
| --- | --- |
| Google, Box, Yandex Disk | `http://127.0.0.1:53682/` |
| Microsoft, Dropbox, pCloud, Zoho | `http://localhost:53682/` |

## Google (Drive, Fotos y Cloud Storage)

1. Entra en <https://console.cloud.google.com/> con tu cuenta de Google.
2. Arriba, en el selector de proyectos, pulsa **Nuevo proyecto**, llámalo `YA! Box` y créalo.
3. **APIs y servicios ▸ Biblioteca**: busca y **habilita** «Google Drive API». Si quieres Google
   Fotos, habilita también «Photos Library API».
4. **APIs y servicios ▸ Pantalla de consentimiento de OAuth** (Google Auth Platform ▸ Branding):
   - Nombre de la app: `YA! Box`; correo de asistencia: el tuyo; si quieres, sube el icono de YA! Box
     (`assets/icons-app/yabox-128.png`).
   - Público (*Audience*): **Externo**.
   - Mientras esté **en pruebas**, solo pueden entrar las cuentas que añadas en **Usuarios de
     prueba** (añade la tuya), y Google pide volver a iniciar sesión cada 7 días. Para que lo use
     cualquiera, pulsa **Publicar la app**; con el permiso completo de Drive, Google revisa la app
     antes de quitar el aviso de «app no verificada».
5. **APIs y servicios ▸ Credenciales ▸ Crear credenciales ▸ ID de cliente de OAuth**:
   - Tipo de aplicación: **App de escritorio**.
   - Nombre: `YA! Box`.
   - Pulsa **Crear** y copia el **ID de cliente** y el **Secreto del cliente**.
   (Las apps de escritorio aceptan solas la dirección de vuelta `http://127.0.0.1:53682/`: no hay
   que escribirla.)
6. Pégalos en YA! Box (**Ayuda ▸ Identidad de YA! Box…**, tarjeta Google) o en los secretos de
   GitHub `YABOX_GOOGLE_CLIENT_ID` y `YABOX_GOOGLE_CLIENT_SECRET`.

Al añadir una nube de Google sin clave, el propio asistente de YA! Box te la pide con estos mismos
campos.

### Si Google muestra un error al iniciar sesión

Google pone el título del error encima de «Detalles de la solicitud». Con una app recién registrada,
los habituales son:

| Error | Qué pasa | Arreglo |
| --- | --- | --- |
| **Error 403: access_denied** | La app está «en pruebas» y tu cuenta no está entre los usuarios de prueba | **Google Auth Platform ▸ Público ▸ Usuarios de prueba ▸ Add users**: añade tu correo de Google (o publica la app) |
| **Error 400: redirect_uri_mismatch** | El ID de cliente es de tipo «Aplicación web»; esos no aceptan la dirección `http://127.0.0.1:53682/` | Crea otro ID de cliente de tipo **App de escritorio** y pégalo con **Revisar la clave** |
| **Error 401: invalid_client** | El ID o el secreto no son los de la consola (una letra de más o de menos) | Cópialos otra vez de **Clientes** y pégalos con **Revisar la clave** |
| **Error 400: admin_policy_enforced** | Es una cuenta de empresa o centro educativo y su administrador no deja usar apps propias | El administrador debe permitir la app «YA! Box» en la consola de Google Workspace |

Mientras YA! Box espera el inicio de sesión de Google, muestra estos mismos arreglos con botones
para **Usuarios de prueba**, **Clientes de OAuth** y **Revisar la clave** (vuelve al paso de la
clave sin salir del asistente). Luego pulsa **Reintentar**.

## Microsoft (OneDrive y SharePoint)

1. Entra en <https://entra.microsoft.com/> (Microsoft Entra) con tu cuenta de Microsoft. Si tu
   cuenta personal no tiene un directorio, créalo gratis desde <https://azure.microsoft.com/free/>
   o usa la cuenta de tu empresa.
2. **Aplicaciones ▸ Registros de aplicaciones ▸ Nuevo registro**:
   - Nombre: `YA! Box`.
   - Tipos de cuenta: **Cuentas en cualquier directorio organizativo y cuentas personales de
     Microsoft** (así sirve para OneDrive personal y de empresa).
   - URI de redirección: plataforma **Web** y `http://localhost:53682/`.
   - Pulsa **Registrar**.
3. En **Información general**, copia el **Id. de aplicación (cliente)**.
4. **Certificados y secretos ▸ Nuevo secreto de cliente**: ponle una descripción (`YA! Box`) y la
   caducidad más larga; copia el **Valor** (solo se ve una vez). Cuando caduque, crea otro y
   cámbialo en YA! Box.
5. **Permisos de API ▸ Agregar un permiso ▸ Microsoft Graph ▸ Permisos delegados**: marca
   `Files.Read`, `Files.ReadWrite`, `Files.Read.All`, `Files.ReadWrite.All`, `offline_access`,
   `User.Read` y, para SharePoint, `Sites.Read.All`.
6. Opcional: en **Personalización de marca** sube el icono de YA! Box para que aparezca en la página
   de inicio de sesión.
7. Pega el ID y el valor del secreto en YA! Box (tarjeta OneDrive / SharePoint) o en los secretos
   `YABOX_MICROSOFT_CLIENT_ID` y `YABOX_MICROSOFT_CLIENT_SECRET`.

**Si Microsoft muestra AADSTS165000** («falta la cookie de contexto de la sesión»): pasa cuando hay
dos inicios de sesión a la vez o uno viejo en otra pestaña. Cierra esa pestaña y pulsa **Reintentar**
en YA! Box: abre una sola pestaña nueva y limpia. Si tu navegador bloquea las cookies de terceros o
está en modo privado, pulsa **Copiar enlace** y pégalo en otro navegador.

## Dropbox

1. Entra en <https://www.dropbox.com/developers/apps> y pulsa **Create app**.
2. **Scoped access**, **Full Dropbox**, y un nombre (Dropbox no deja usar su propio nombre en el de
   la app; `YA! Box` vale si está libre, si no, por ejemplo `YA! Box Discos`). Pulsa **Create app**.
3. Pestaña **Settings**: en **Redirect URIs** añade `http://localhost:53682/` y pulsa **Add**.
4. Pestaña **Permissions**: marca `files.metadata.read`, `files.metadata.write`,
   `files.content.read`, `files.content.write`, `sharing.read` y `sharing.write`; pulsa **Submit**.
5. En **Settings**, copia **App key** (el ID de cliente) y **App secret** (pulsa **Show**).
6. Mientras la app esté en desarrollo la pueden usar hasta 500 cuentas; para más, pide **Apply for
   production** en **Settings**.

## Box

1. Entra en <https://app.box.com/developers/console> y pulsa **Create Platform App** (o **Create New
   App**).
2. **Custom App**, autenticación **User Authentication (OAuth 2.0)**, nombre `YA! Box`.
3. Pestaña **Configuration**:
   - **Redirect URIs**: `http://127.0.0.1:53682/`.
   - **Application Scopes**: **Read all files and folders stored in Box** y **Write all files and
     folders stored in Box**.
   - Pulsa **Save Changes**.
4. Copia **Client ID** y **Client Secret** (en **OAuth 2.0 Credentials**).

## pCloud

1. Entra en <https://docs.pcloud.com/my_apps/> con tu cuenta de pCloud y pulsa **New app**.
2. Nombre `YA! Box`; permisos de **gestionar archivos**; **Redirect URIs**: `http://localhost:53682/`.
3. Copia **Client ID** y **Client secret**.

## Yandex Disk

1. Entra en <https://oauth.yandex.com/> y pulsa **Create app**.
2. Nombre `YA! Box`; plataforma **Web services** con la **Redirect URI** `http://127.0.0.1:53682/`.
3. Permisos de **Yandex.Disk REST API**: leer, escribir y ver la información del disco.
4. Copia **ClientID** y **Client secret**.

## Zoho WorkDrive

1. Entra en <https://api-console.zoho.com/> y pulsa **Add Client ▸ Server-based Applications**.
2. Nombre `YA! Box`, la dirección de tu página (o la del repositorio de GitHub) y **Authorized
   Redirect URIs** `http://localhost:53682/`.
3. Copia **Client ID** y **Client Secret**.

## En iPhone, iPad y Android

**No hace falta crear IDs de cliente de tipo Android ni iOS** (los que piden la huella digital SHA-1
del certificado o el identificador de paquete): esos son para apps que inician sesión con el kit de
Google. YA! Box inicia sesión igual en todos los sistemas, con su motor y la dirección
`http://127.0.0.1:53682/`, así que usa **el mismo ID de tipo «App de escritorio»** en el Mac,
Windows, Linux, Android, iPhone e iPad.

Las mismas claves sirven: la compilación de GitHub las lleva dentro y, en la app, están en
**Ajustes ▸ Identidad**. En iPhone y iPad la página de inicio de sesión se abre dentro de YA! Box
(la vista de Safari) y se cierra sola al terminar; en Android se abre en tu navegador: inicia
sesión y vuelve a YA! Box.
