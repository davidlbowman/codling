import { ReactNode, useMemo } from 'react'; //~
import { Currency } from '../money/currency'; //~
import { Tooltip, type TooltipProps } from './Tooltip';
import type { Product } from '../products';

interface Props {
  product: Product;
  currency: Currency;
  placement?: TooltipProps['placement'];
  children?: ReactNode;
}

export function PriceTag({ product, currency, placement = 'top', children }: Props) {
  const price = useMemo(
    () => new Intl.NumberFormat(undefined, { style: 'currency', currency }).format(product.price),
    [product.price, currency],
  );
  return (
    <Tooltip text="Includes tax" placement={placement}>
      <strong>{price}</strong>
      {children}
    </Tooltip>
  );
}
