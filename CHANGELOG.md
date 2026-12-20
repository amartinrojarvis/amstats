# Historial de cambios

## 0.4.8 — 2026-12-20

- El progreso de **Liberar RAM** se muestra ahora en la línea de subtítulo del panel (justo bajo el valor grande), con contador `x/N` y el paso actual, en lugar de la línea de estado inferior. Ya no se sobrescribe en cada refresco ni se pierde al terminar.

## 0.4.7 — 2026-12-20

- El panel de RAM incorpora RAMOps: el botón **Liberar RAM** muestra primero la vista previa del plan (apps, huella física y motivo) y, al confirmar, cierra una a una con `terminate`, esperando la terminación real de cada app y deteniéndose al alcanzar presión normal o 1 GiB disponible.
- Las candidatas son las apps opcionales de la lista de RAMOps (VLC, WhatsApp) con huella por encima del umbral (máximo entre 256 MiB y el 3 % de la RAM) y presión elevada o crítica; WhatsApp exige además 512 MiB. La identidad se verifica por PID y hora de arranque antes de cada cierre.
- La línea de estado informa de cada paso y del resultado final; sin candidatas lo dice sin cerrar nada.

## 0.4.6 — 2026-12-02

- Versión 0.4.5 publicada con el panel de batería, más frases llanas en la línea de estado; incluye los arreglos de cierre de la app al pulsar `Carga 100 %`.

## 0.4.5 — 2026-12-02

- El botón `Carga 100 %` ya no cierra la app: `OwnedCf` ignora el handle nulo y `set_full_charge` mantiene vivas las claves y los números mientras powerd recorre el diccionario.
- El panel sigue mostrando el tope real leído de `pmset -g battlimit`; `IOPSCopyBatteryLevelLimits()` devuelve `NULL` en este equipo y el `IOReturn` de cada llamada privada aparece en la línea de estado.
- La línea de estado usa frases llanas de resultado en lugar de los códigos `IOReturn` en hexadecimal (`Límite fijado al 100%`, `powerd lo deja sin privilegio`).

## 0.4.4 — 2026-12-02

- El panel de batería añade el hecho `LÍMITE · CARGA` con el tope de carga informado por powerd, y el botón `Carga 100 %` fija ese tope en carga completa bajo demanda.
- La lectura del límite usa la tabla de powerd y, si devuelve `NULL`, el informe de `pmset -g battlimit`; el `IOReturn` de cada llamada se refleja en la línea de estado.

## 0.4.3 — 2026-11-09

- El número de batería se dibuja una sola vez en blanco sobre la barra de nivel, sin la segunda pasada recortada que partía los dígitos contra el fondo.
- El cuerpo de la batería recupera un borde de 1 pt en el mismo gris apagado que el texto superior, con el relleno de nivel recortado a esa silueta.

## 0.4.2 — 2026-11-09

- La salud de batería muestra la capacidad máxima informada por macOS, en lugar del cociente de capacidad bruta/diseño. La consulta se realiza bajo demanda y su caché se conserva al cerrar, pausar o cambiar de panel.
- El tiempo restante usa los minutos de la misma batería interna y la misma instantánea de estado que `pmset`, sin cálculos adicionales ni mezcla con la autonomía global del equipo.
- Menos trabajo por actualización: formato de valores sin construir detalles descartados, ayudas actualizadas de forma independiente del redibujado y reutilización de iconos y fuentes.
- Ranking de procesos con selección de los diez primeros antes de ordenar; se mantienen la agrupación, el desglose y los órdenes de E/S.
- Los lectores GPU y red consultan solo los PID que ya conocen sus fuentes, sin volver a enumerar todos los procesos del Mac.
- Lectura de nettop por bloques, sin cadenas ni vectores temporales por línea y reutilizando las tablas de contadores. Los procesos auxiliares se siguen cerrando al salir de sus paneles.
- Revisión general de eficiencia, pruebas de los seis colectores y mediciones documentadas, manteniendo las métricas y frecuencias existentes.

## 0.4.1 — 2026-11-09

- Indicadores más estrechos: 185 pt de anchos solicitados con los seis visibles, frente a 206 pt.
- Batería gráfica sin contorno exterior, con nivel de carga, número integrado sin `%`, rayo al cargar y tiempo estimado encima; si no procede mostrar tiempo, indica AC, CARGA o BAT.
- Autonomía mediante la estimación de macOS; validación de unidades, estados desconocidos y centinelas de tiempo, sin aumentar la frecuencia de lectura.

## 0.4.0 — 2026-11-07

- Ajustes organizados en pestañas General y Actualizaciones, con versión instalada, búsqueda manual y preferencias automáticas en un único lugar.
- Acceso directo a Buscar actualizaciones desde el detalle de cada recurso y desde Resumen; se mantiene el menú contextual y el atajo ⌘U.
- Menú agrupado por navegación, detalles e información/salida. Acerca de conserva la información del producto y enlaza a la pestaña de actualizaciones.
- Navegación coherente entre Ajustes, Resumen y Acerca de: la vista anterior se oculta y la nueva se trae al frente.
- Botones Separar y A la barra con ayuda contextual, textos de configuración más claros y fila propia de navegación en los paneles para no recortar el estado.
- La búsqueda de actualizaciones cierra el detalle de origen; los errores modales liberan el estado de la app antes de esperar la respuesta.

## 0.3.2 — 2026-11-07

- Corrige la apertura de Ajustes desde el menú contextual de cualquier indicador, tanto con clic derecho como con Control-clic.
- Recupera también las acciones de Resumen, Acerca de, Buscar actualizaciones y selección de detalles desde ese menú.
- Permite atender las actualizaciones de la interfaz mientras el menú está abierto, sin bloquear el estado de la aplicación.

## 0.3.1 — 2026-11-06

- Corrige la selección desde la barra: cada indicador tiene un botón nativo con identidad propia, sin deducir el recurso de las coordenadas del evento.
- CPU abre CPU, batería abre batería y el desplegable se ancla al indicador pulsado.
- Elimina la apertura automática de ventanas al usar el menú o los atajos. La ventana separada solo se crea al pulsar «Fijar»; volver a la barra recupera el desplegable.
- Elimina el resaltado de fondo del bloque completo y conserva las dos líneas compactas: 206 pt de anchos solicitados, dentro de los 212 pt anteriores.
- Solo redibuja el indicador cuyo texto cambia, sin temporizadores ni lecturas adicionales.

## 0.3.0 — 2026-11-06

- Panel contextual para cada indicador, con tarjetas, pestañas, colores por recurso y opción de fijar como ventana.
- Gráficos de barras LED/LCD con historial local de 60 segundos. Red dividida desde el centro: subida arriba, descarga abajo, con escala común.
- Subida en la línea superior de la barra y descarga en la inferior; cada línea selecciona su orden de procesos.
- Procesos de mayor a menor consumo para CPU, RAM, GPU, disco, red y energía, agrupables por app y con desglose, PID y memoria.
- Pausa de lecturas, orden estable al pasar el cursor y atajos ⌘1–⌘6.
- Potencia declarada del cargador, carga/descarga de batería, salud estimada, ciclos y capacidad; identificación de procesos que impiden reposo.
- Consultas de procesos solo mientras el detalle esté visible; lector de red único que termina al cerrar, pausar o cambiar de recurso. Gráficos sin animaciones ni temporizadores adicionales.
- Dieciséis pruebas y validación de formato, Clippy y firma del bundle.

## 0.2.0 — 2026-11-06

- Comprobación diaria de nuevas versiones con Sparkle 2.10.1, búsqueda manual e instalación desde la app.
- Instalación automática opcional; preferencias persistentes y verificación Ed25519 del feed y del archivo antes de extraerlo.
- Acerca de con versión, autoría de Alberto Martín y enlaces a X e Instagram (@amartinro), además del repositorio.
- Versiones del ejecutable y del bundle sincronizadas desde Cargo.toml; scripts para preparar releases firmadas.
- Repositorio y descargas públicos. La versión 0.1.0 necesita una primera instalación manual de 0.2.0.

## 0.1.0 — 2026-11-06

Primera versión de AMStats para macOS 13+ en Apple Silicon.

- CPU, RAM, GPU, almacenamiento, subida/bajada y batería con estimaciones del sistema.
- Barra unificada de 212 pt, alineada en dos líneas, con unidades abreviadas y detalle al pulsar.
- Resumen nativo, ajustes con vista previa, indicadores individuales e inicio automático mediante ServiceManagement.
- Intervalos de 1, 2 y 5 segundos; ahorro en batería, pausa en reposo y colectores desactivables.
- Lecturas Mach/IOKit, un hilo de muestreo, paneles creados bajo demanda y redibujado solo cuando cambia el texto.
- Diez pruebas, scripts de empaquetado y medición, y verificación automática en GitHub Actions.
- Mediciones locales documentadas frente a Stats, con condiciones y límites explícitos.

La aplicación descargable usa firma local ad hoc y no está notarizada. La compatibilidad de las propiedades de GPU depende de macOS. Los ciclos físicos completos de descarga/reposo y todas las generaciones de Apple Silicon todavía no se han validado.
