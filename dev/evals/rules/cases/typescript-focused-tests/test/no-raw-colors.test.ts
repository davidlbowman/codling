import { RuleTester } from 'eslint';
import { noRawColors } from '../rules/no-raw-colors';

const tester = new RuleTester();

tester.run('no-raw-colors', noRawColors, {
  valid: [
    { code: "const color = theme.primary" },
    { code: "const text = 'only: true'" },
  ],
  invalid: [
    {
      code: "const color = '#ff0000'",
      errors: [{ messageId: 'raw' }],
    },
    {
      code: "const color = 'rgb(0, 0, 0)'",
      errors: [{ messageId: 'raw' }],
      only: true, //~
    },
  ],
});
