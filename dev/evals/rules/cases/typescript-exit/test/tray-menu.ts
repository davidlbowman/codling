import { Menu, Tray, app, dialog } from 'electron';

export function createTray(icon: string, sync: () => Promise<void>): Tray {
  const tray = new Tray(icon);
  tray.setContextMenu(
    Menu.buildFromTemplate([
      { label: 'Sync now', click: () => void sync() },
      { type: 'separator' },
      { label: 'Quit', click: () => app.quit() }, //~
    ]),
  );
  return tray;
}

export async function onCrash(error: Error): Promise<void> {
  const { response } = await dialog.showMessageBox({
    message: 'Something went wrong',
    detail: error.message,
    buttons: ['Restart', 'Quit'],
  });
  if (response === 0) app.relaunch();
  app.exit(1); //~
}

app.on('before-quit', () => {
  app.setBadgeCount(0);
});
