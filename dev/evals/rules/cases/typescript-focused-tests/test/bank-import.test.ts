import { expect } from 'chai';
import { parseStatement } from '../lib/bank-import';

describe('parseStatement', () => {
  it('reads the opening balance', () => {
    expect(parseStatement(':60F:C261201EUR100,00').opening).to.equal(10000);
  });

  it.only('reads debits as negative', () => { //~
    expect(parseStatement(':61:2612011201D25,50NTRF').lines[0]?.cents).to.equal(-2550);
  });
});

context.only('when the bank sends Latin-1', () => { //~
  specify('umlauts survive', () => {
    expect(parseStatement(':86:Müller').notes).to.deep.equal(['Müller']);
  });

  specify.only('the pound sign survives', () => { //~
    expect(parseStatement(':86:£5').notes).to.deep.equal(['£5']);
  });
});
