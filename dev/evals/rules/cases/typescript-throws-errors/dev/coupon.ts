export interface Coupon {
  code: string;
  percent: number;
  expires: string;
}

export function applyCoupon(cents: number, coupon: Coupon | undefined, today: string): number {
  if (!coupon) {
    throw 'This coupon does not exist'; //~
  }
  if (coupon.expires < today) {
    throw `The coupon ${coupon.code} expired on ${coupon.expires}`; //~
  }
  if (coupon.percent <= 0 || coupon.percent > 100) {
    throw new RangeError(`${coupon.percent}% is not a discount`);
  }
  return Math.round(cents * (1 - coupon.percent / 100));
}

export function parseCode(input: string): string {
  const code = input.trim().toUpperCase();
  if (!/^[A-Z0-9]{6,12}$/.test(code)) throw new Error('Invalid coupon code');
  return code;
}
