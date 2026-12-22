# PuroWin 0.1

## Сборка APK
Залейте содержимое этой папки (вместе с .github) в репозиторий GitHub.
Вкладка Actions → APK → скачайте артефакт PuroWin.

## Что нужно на телефоне (только ARM64)
1. Разрешить PuroWin «Доступ ко всем файлам» в настройках Android.
2. Положить в Download архив purowin-runtime.tar.gz:

    proot            (сборка для Android, из Termux)
    loader           (loader от proot)
    libtalloc.so.2
    rootfs/          (Linux ARM64 с box64 и Xvfb в PATH и Wine x86_64 в /opt/wine)

   Упаковывать: tar --hard-dereference -czf purowin-runtime.tar.gz proot loader libtalloc.so.2 rootfs

## Пока нет
Русской раскладки, DirectX-ускорения (DXVK/Turnip) и звука.
