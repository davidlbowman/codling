export interface FileNode {
  kind: 'file';
  name: string;
  content: string;
}

export interface Folder {
  kind: 'folder';
  name: string;
  children: Map<string, FileNode | Folder>;
}

export class ProjectTree {
  readonly root: Folder = { kind: 'folder', name: '', children: new Map() };

  mkdir(path: string): Folder {
    let folder = this.root;
    for (const name of path.split('/').filter(Boolean)) {
      let next = folder.children.get(name);
      if (next?.kind === 'file') throw new Error(`${path} goes through a file`);
      if (!next) {
        next = { kind: 'folder', name, children: new Map() };
        folder.children.set(name, next);
      }
      folder = next;
    }
    return folder;
  }

  writeFile(folder: string, name: string, content: string): void {
    this.mkdir(folder).children.set(name, { kind: 'file', name, content });
  }

  readdir(folder: string): string[] {
    return [...this.mkdir(folder).children.keys()].sort();
  }
}

const fs = new ProjectTree();
fs.writeFile('src', 'index.html', '<h1>readFileSync</h1>');

export const starter = fs;
