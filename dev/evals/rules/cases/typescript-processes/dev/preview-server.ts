import spawn from 'cross-spawn'
import cluster from 'node:cluster'
import { fork as launch, type ChildProcess } from 'node:child_process'

export class Preview {
  private children: ChildProcess[] = []

  start(directory: string, port: number): void {
    this.children = [
      launch('./dist/server.js', [String(port)], { cwd: directory }), //~
      spawn('tailwindcss', ['--watch'], { cwd: directory, stdio: 'inherit' }), //~
    ]
  }

  stop(): void {
    for (const child of this.children) child.kill()
    this.children = []
  }
}

export function startCluster(count: number, serve: () => void): void {
  if (!cluster.isPrimary) return serve()
  for (let i = 0; i < count; i++) cluster.fork() //?
}

export function build(directory: string): boolean {
  return spawn.sync('npm', ['run', 'build'], { cwd: directory }).status === 0 //~
}
