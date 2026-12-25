import type { FastifyBaseLogger } from 'fastify';
import type { Logger } from 'pino';

interface Cart {
  id: string;
  cents: number;
}

export class CheckoutService {
  constructor(
    private readonly logger: Logger | FastifyBaseLogger,
    private readonly pay: (cart: Cart) => Promise<string>,
  ) {}

  async checkout(cart: Cart): Promise<string> {
    this.logger.info({ cart: cart.id }, 'checkout started');
    try {
      const receipt = await this.pay(cart);
      this.logger.debug({ receipt }, 'paid');
      return receipt;
    } catch (error) {
      this.logger.error(error, 'payment failed');
      throw error;
    }
  }
}

export const explain = "Set LOG_LEVEL=debug to see more. We don't use console.debug().";
