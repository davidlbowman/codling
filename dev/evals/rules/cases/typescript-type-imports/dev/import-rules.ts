import ts from 'typescript'; //~
import * as estree from 'estree'; //~
import { Severity } from './severity';
import { Reporter as Report } from './reporter'; //~

export type AnyNode = ts.Node | estree.Node;

export interface Rule {
  name: string;
  severity: Severity;
  check(node: AnyNode, report: Report): void;
}

export const noDefaultExport: Rule = {
  name: 'no-default-export',
  severity: Severity.Warning,
  check(node, report) {
    if ('type' in node && node.type === 'ExportDefaultDeclaration') {
      report.add('Give it a name', node);
    }
  },
};
