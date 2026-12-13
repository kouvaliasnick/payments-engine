# Transaction fixtures

Each folder is an independent run starting with empty accounts. Open a case to see the inputs, the expected result, the balance after each step and a mistake the case can expose. The [account rules](../../README.md#account-rules) explain the policy behind the calculations.

Use `transactions.csv` as input and `accounts.csv` as expected standard output. An empty expected file marks a failed run. For these cases, `error.txt` lists the required lowercase diagnostic phrases, one per line. The runner matches whole words regardless of capitalization or punctuation. Data rows start at 1 after the header. See [running the tests](../../README.md#checking-the-results). A successful file with no transactions still prints the header.

For example, compare [spending exactly the balance](e02-exact-available/README.md) with [requesting one unit more](e02-one-unit-over/README.md). Only the final amount changes. The first request leaves zero, while the second leaves the full balance available.

[Payments](#payments) · [Disputes and settlement](#disputes-and-settlement) · [Locked accounts](#locked-accounts) · [Registration and nonpositive payments](#registration-and-nonpositive-payments) · [Deficits and references](#deficits-and-references) · [Arithmetic and identifiers](#arithmetic-and-identifiers) · [CSV and decimal validation](#csv-and-decimal-validation)

## Payments

### E01 File order

- [Payments follow file order even when IDs decrease](e01-ordinary-payments/README.md)

### E02 Withdrawal limits

- [Withdrawing the entire available balance succeeds](e02-exact-available/README.md)
- [An oversized withdrawal leaves the balance intact](e02-insufficient/README.md)
- [A withdrawal exceeds available funds by 0.0001](e02-one-unit-over/README.md)
- [Withdrawal limits are per client and include the full amount released](e02-client-isolation-and-fractional-release/README.md)

## Disputes and settlement

### E03 Disputing a deposit

- [The unheld portion remains spendable](e03-can-spend-available/README.md)
- [Held funds cannot cover a shortfall of 0.0001](e03-cannot-spend-held/README.md)
- [A chargeback removes the held credit and locks the account](e03-charged-back/README.md)
- [Only the disputed deposit moves into held funds](e03-disputed/README.md)
- [Resolving a dispute releases the credit once](e03-resolved/README.md)

### E04 Disputing a withdrawal

- [A resolution cannot refund a withdrawal](e04-resolve-withdrawal/README.md)
- [A withdrawal reference creates no hold](e04-withdrawal-disputed/README.md)

### E05 Withdrawals and unrelated holds

- [A chargeback on a completed withdrawal cannot consume a deposit hold](e05-chargeback-withdrawal/README.md)
- [A chargeback on a rejected withdrawal cannot consume a deposit hold](e05-rejected-withdrawal-chargeback/README.md)
- [A rejected withdrawal cannot create a second hold](e05-rejected-withdrawal-disputed/README.md)
- [Resolving a rejected withdrawal cannot release a deposit hold](e05-rejected-withdrawal-resolved/README.md)
- [Resolving a completed withdrawal cannot release a deposit hold](e05-resolve-withdrawal/README.md)
- [A completed withdrawal cannot create a second hold](e05-withdrawal-and-hold/README.md)

### E06 Partially spent deposits

- [Reversing a partially spent credit exposes the shortfall](e06-charged-back/README.md)
- [Negative availability blocks even the smallest withdrawal](e06-negative-available-withdrawal/README.md)
- [A partially spent credit is held in full](e06-partial-spend/README.md)
- [Releasing a full hold restores only the unspent funds](e06-resolved/README.md)

### E07 Fully spent deposits

- [A fully spent deposit leaves a deficit when reversed](e07-charged-back/README.md)
- [A zero total can still carry a full hold](e07-fully-spent/README.md)
- [Resolving a fully spent deposit restores zero availability](e07-resolved/README.md)

### E08 Repeated disputes

- [The first dispute reserves one credit](e08-first-hold/README.md)
- [A repeated dispute cannot reserve the same credit twice](e08-repeated-dispute/README.md)
- [One chargeback settles both reports on a single credit](e08-single-chargeback/README.md)
- [One resolution clears a repeated dispute](e08-single-resolve/README.md)

### E09 Equal deposits

- [Equal deposits can each have an active hold](e09-equal-credits/README.md)
- [The second deposit remains reversible after the first resolves](e09-only-second-reversible/README.md)
- [Resolving one of two equal deposits releases only its own hold](e09-release-first/README.md)
- [Repeating the first of two claims preserves both holds](e09-repeat-first/README.md)

### E10 Disputes after resolution

- [A reopened dispute supports a chargeback](e10-charged-back/README.md)
- [A resolved credit can be disputed again](e10-reopened/README.md)
- [A resolution leaves the original credit in place](e10-resolved/README.md)

### E11 Finality of a chargeback

- [A resolved dispute cannot be charged back without a fresh claim](e11-after-resolve-chargeback/README.md)
- [A repeated resolution cannot release funds twice](e11-after-resolve-resolve/README.md)
- [Repeating a chargeback cannot debit the account twice](e11-after-reversal-chargeback/README.md)
- [A reversed deposit cannot enter dispute again](e11-after-reversal-dispute/README.md)
- [A resolution cannot restore a reversed credit](e11-after-reversal-resolve/README.md)
- [A fresh dispute cannot enable a second reversal](e11-cannot-reverse-again/README.md)

## Locked accounts

### E12 Releasing funds after a lock

- [An existing hold can be released after the lock](e12-existing-hold-resolved/README.md)
- [The first reversal locks the account while another hold remains](e12-immediate-lock/README.md)
- [Releasing a hold does not restore withdrawal rights](e12-released-funds-frozen/README.md)
- [The second hold can be released after the first reversal](e12-locked-resolve/README.md)

### E13 Independent chargebacks

- [The smaller credit can be reversed after the larger one](e13-larger-first/README.md)
- [A repeated reversal cannot consume a different hold](e13-reversed-id-cannot-consume-other-hold/README.md)
- [The larger credit can be reversed after the smaller one](e13-smaller-first/README.md)
- [Reversing the smaller credit leaves the larger hold intact](e13-smaller-first-lock/README.md)

### E14 Timing of a second claim

- [Two spent credits can both be held before the lock](e14-both-claims/README.md)
- [Both spent credits can be reversed when both claims predate the lock](e14-early-chargeback/README.md)
- [A claim opened before lock survives the first reversal](e14-early-hold/README.md)
- [An early report can be resolved despite the deficit](e14-early-resolve/README.md)
- [The first report reserves one of two spent credits](e14-first-claim/README.md)
- [The first reversal records only its own shortfall](e14-first-reversal/README.md)
- [A late report can lead to the second reversal](e14-late-chargeback/README.md)
- [A report arriving after lock still reserves the earlier credit](e14-late-hold/README.md)
- [Releasing a late hold leaves the original deficit](e14-late-resolve/README.md)
- [Both credits can be spent before either is disputed](e14-spent/README.md)
- [A late claim can move a deficit by one ten-thousandth](e14-spent-before-lock/README.md)

### E15 Repayment attempts after a lock

- [A chargeback cannot debit the rejected payment of 6.0001](e15-above-chargeback/README.md)
- [A locked account rejects a payment just above the deficit](e15-above-deposit/README.md)
- [A dispute cannot reserve a rejected payment of 6.0001](e15-above-dispute/README.md)
- [A chargeback establishes the deficit before repayment](e15-before-repayment/README.md)
- [A chargeback cannot debit the rejected payment of 5.9999](e15-below-chargeback/README.md)
- [A locked account rejects a payment just below the deficit](e15-below-deposit/README.md)
- [A dispute cannot reserve a rejected payment of 5.9999](e15-below-dispute/README.md)
- [A chargeback cannot debit the rejected payment of 6.0000](e15-exact-chargeback/README.md)
- [A locked account rejects an exact repayment](e15-exact-deposit/README.md)
- [A dispute cannot reserve a rejected payment of 6.0000](e15-exact-dispute/README.md)
- [A chargeback cannot debit the rejected payment of 0.0001](e15-minimum-chargeback/README.md)
- [A locked account rejects the smallest positive payment](e15-minimum-deposit/README.md)
- [A dispute cannot reserve a rejected payment of 0.0001](e15-minimum-dispute/README.md)

### E16 Positive balances after a lock

- [A positive balance does not postpone the lock](e16-immediate-lock/README.md)
- [A positive locked account rejects new funding](e16-new-deposit/README.md)
- [A lock blocks a withdrawal smaller than available funds](e16-withdrawal/README.md)
- [A lock applies only to its own client](e16-other-client/README.md)
- [A surviving credit remains disputable after lock](e16-new-claim/README.md)
- [Repeating a late claim creates no second hold](e16-repeated-claim/README.md)
- [Resolving the late dispute releases 60 once](e16-resolve/README.md)
- [A release does not let the client withdraw the full 60](e16-withdraw-released/README.md)
- [A released deposit can be disputed again while locked](e16-reopen/README.md)
- [A reopened claim can remove the last credit](e16-reverse/README.md)
- [A repeated reversal cannot deepen the loss](e16-repeat-reversal/README.md)
- [A chargeback cannot cross client boundaries](e16-foreign-chargeback/README.md)
- [A client cannot dispute another client’s credit](e16-foreign-dispute/README.md)
- [A resolution cannot cross client boundaries](e16-foreign-resolve/README.md)
- [Another client can spend while client 7 is locked](e16-unlocked-client-spends/README.md)
- [A locked account cannot spend even 0.0001](e16-locked-withdrawal/README.md)

### E17 Invalid settlements

- [Invalid chargebacks cannot prevent later spending](e17-still-unlocked/README.md)
- [An undisputed credit cannot trigger a chargeback](e17-undisputed-chargeback/README.md)
- [An existing deposit needs an active hold before release](e17-undisputed-resolve/README.md)
- [An unknown chargeback cannot lock an account](e17-unknown-chargeback/README.md)
- [An unknown dispute leaves existing funds available](e17-unknown-dispute/README.md)
- [An unknown resolution has no effect](e17-unknown-resolve/README.md)
- [Only the valid reversal locks the account](e17-valid-chargeback/README.md)
- [An ignored chargeback leaves the deposit eligible](e17-valid-dispute/README.md)

## Registration and nonpositive payments

### E18 First appearance without a credit

- [A first withdrawal leaves a visible unlocked account](e18-first-withdrawal/README.md)
- [A first dispute leaves a visible unlocked account](e18-first-dispute/README.md)
- [A first resolution leaves a visible unlocked account](e18-first-resolve/README.md)
- [A first chargeback leaves a visible unlocked account](e18-first-chargeback/README.md)

### E19 First appearance through a chargeback

- [An unmatched first chargeback cannot block a later deposit](e19-funding-after-chargeback/README.md)
- [A first chargeback cannot settle another client’s dispute](e19-foreign-hold/README.md)

### E20 Zero and minimum deposits

- [A zero deposit registers an empty account](e20-first-zero/README.md)
- [A dispute on zero leaves the account unchanged](e20-zero-dispute/README.md)
- [A zero deposit cannot lead to a freeze](e20-zero-chargeback/README.md)
- [The smallest positive credit remains reversible](e20-minimum-chargeback/README.md)

### E21 Zero deposits on a funded account

- [References to zero leave unrelated funds accessible](e21-zero-with-funds/README.md)
- [An ignored chargeback cannot block a funded withdrawal](e21-withdraw-after-zero/README.md)

### E22 Zero deposits during a dispute

- [A resolution on zero preserves another hold](e22-other-hold-resolve/README.md)
- [A chargeback on zero preserves another hold](e22-other-hold-chargeback/README.md)
- [Zero cannot clear an existing lock](e22-zero-after-lock/README.md)
- [A real credit still posts after repeated zero requests](e22-credit-after-zero/README.md)

### E23 First withdrawal of zero

- [A zero withdrawal still identifies the client](e23-first-zero-withdrawal/README.md)

### E24 Zero and minimum withdrawals

- [Zero leaves the smallest credit intact](e24-zero-withdrawal/README.md)
- [A withdrawal of 0.0001 spends the last unit](e24-minimum-withdrawal/README.md)
- [Processing continues after a zero withdrawal](e24-spend-after-zero/README.md)

### E25 Zero withdrawals after a lock

- [A resolution on a zero withdrawal preserves the actual hold](e25-withdrawal-resolve/README.md)
- [A chargeback on a zero withdrawal preserves the actual hold](e25-withdrawal-chargeback/README.md)
- [The original dispute can still settle](e25-settle-original/README.md)
- [A zero request preserves an existing lock](e25-locked-withdrawal/README.md)

### E26 First appearance through a negative payment

- [First appearance through a negative deposit](e26-first-negative-deposit/README.md)
- [First appearance through a negative withdrawal](e26-first-negative-withdrawal/README.md)

### E27 Negative payments between credits

- [A negative deposit between two deposits](e27-negative-deposit-between-credits/README.md)
- [A negative withdrawal between two deposits](e27-negative-withdrawal-between-credits/README.md)

### E28 Negative payments during a deficit

- [A negative deposit after a chargeback](e28-locked-negative-deposit/README.md)
- [A negative withdrawal after a chargeback](e28-locked-negative-withdrawal/README.md)
- [References to a negative deposit](e28-negative-deposit-references/README.md)
- [References to a negative withdrawal](e28-negative-withdrawal-references/README.md)

## Deficits and references

### E29 Covering an unlocked deficit

- [Deposit 50 while 80 short](e29-below-deficit/README.md)
- [Deposit 80 while 80 short](e29-exact-deficit/README.md)
- [Deposit 120 while 80 short](e29-above-deficit/README.md)
- [One unit above the available surplus](e29-over-available/README.md)
- [Spend exactly the available surplus](e29-spend-surplus/README.md)
- [Reverse only the original deposit](e29-original-reversed/README.md)
- [Release the original hold](e29-original-released/README.md)

### E30 Disputing the covering credit

- [Dispute the entire second deposit](e30-both-disputed/README.md)
- [Reverse the first deposit with both holds open](e30-first-reversed/README.md)
- [Reverse the remaining deposit after lock](e30-both-reversed/README.md)

### E31 Settling the correct hold

- [A chargeback names the other equal deposit](e31-wrong-id/README.md)
- [The same chargeback names a disputed deposit](e31-matching-id/README.md)
- [Release the original hold after an unrelated chargeback](e31-resolve-after-miss/README.md)
- [Reverse the original hold after an unrelated chargeback](e31-chargeback-after-miss/README.md)

### E32 Premature references

- [A deposit arrives after a dispute on its ID](e32-dispute-before-deposit/README.md)
- [A resolution precedes the dispute](e32-resolve-before-dispute/README.md)
- [A chargeback precedes the dispute](e32-chargeback-before-dispute/README.md)
- [A fresh dispute follows an ignored one](e32-fresh-dispute/README.md)

## Arithmetic and identifiers

### E33 Exact arithmetic and limits

- [Spend the exact remainder](e33-exact-tenths/README.md)
- [Reach the largest balance by addition](e33-maximum-balance/README.md)
- [Distinguish adjacent large payments](e33-one-unit-left/README.md)
- [Hold the maximum deposit after spending it](e33-maximum-held/README.md)
- [Reach the signed minimum with two reversals](e33-minimum-balance/README.md)

### E34 Overflow and underflow

- [Deposit exceeds the signed range](e34-oversized-deposit/README.md) — expected error
- [Withdrawal amount is below the signed minimum](e34-undersized-withdrawal/README.md) — expected error
- [A later overflow invalidates the entire report](e34-additional-credit/README.md) — expected error
- [Only the derived total exceeds the range](e34-derived-total/README.md) — expected error
- [The second dispute exceeds the held limit](e34-combined-holds/README.md) — expected error
- [A late dispute would push available below the minimum](e34-available-underflow/README.md) — expected error

### E35 Eligibility at the limits

- [Reject a locked credit before calculating its effect](e35-locked-credit/README.md)
- [The same eligible credit exceeds the balance limit](e35-unlocked-credit/README.md) — expected error
- [The lock cannot hide an oversized input](e35-locked-input-overflow/README.md) — expected error
- [Insufficient funds prevent an impossible debit](e35-insufficient-withdrawal/README.md)
- [Ignore a repeated dispute at the held limit](e35-repeated-hold/README.md)

### E36 Effects on the following record

- [A deposit cannot retry an earlier withdrawal](e36-funding-after-decline/README.md)
- [Spend released funds immediately](e36-spend-after-resolution/README.md)
- [A resolution names the wrong deposit](e36-unrelated-resolution/README.md)

### E37 Identifier boundaries

- [Client 0 withdraws under transaction 0](e37-zero-client-withdrawal/README.md)
- [A dispute finds deposit 0](e37-zero-transaction-dispute/README.md)
- [Release the hold on deposit 0](e37-zero-transaction-resolve/README.md)
- [Reverse deposit 0 and lock its owner](e37-zero-transaction-chargeback/README.md)
- [Zero and maximum identifiers coexist](e37-both-id-boundaries/README.md)

### E38 Ownership checks

- [A dispute names another client’s credit](e38-foreign-dispute/README.md)
- [The owner can still dispute the deposit](e38-owner-dispute/README.md)
- [A mismatched resolution preserves both holds](e38-foreign-resolve/README.md)
- [The owner can still release the original hold](e38-owner-resolve/README.md)
- [A mismatched chargeback preserves both holds](e38-foreign-chargeback/README.md)
- [The owner can still reverse the original hold](e38-owner-chargeback/README.md)

## CSV and decimal validation

### E39 Header validation

- [Column names determine the client and payment ID](e39-reordered-columns/README.md)
- [An empty amount field still needs a column](e39-missing-amount/README.md) — expected error
- [Trimming reveals a duplicate client column](e39-duplicate-client/README.md) — expected error
- [An output field cannot supply the initial lock](e39-extra-locked/README.md) — expected error
- [Four columns alone cannot establish a valid header](e39-unknown-name/README.md) — expected error

### E40 Empty files and header only files

- [A valid header with no transactions produces an empty report](e40-header-only/README.md)
- [A zero-byte file has no input header](e40-empty-file/README.md) — expected error

### E41 Reordered amount fields

- [Empty amount fields preserve the positions of both IDs](e41-interior-amount/README.md)

### E42 Record width

- [A short dispute stops the run before the withdrawal](e42-short-dispute/README.md) — expected error
- [An explicit empty amount preserves the hold](e42-complete-dispute/README.md)
- [A surplus field withholds the report for both clients](e42-surplus-field/README.md) — expected error

### E43 Amounts on references

- [A supplied amount could change the size of the claim](e43-conflicting-dispute/README.md) — expected error
- [A matching amount still violates the reference contract](e43-matching-resolve/README.md) — expected error
- [Zero does not stand for a full chargeback](e43-zero-chargeback/README.md) — expected error
- [Check the amount before looking up a missing deposit](e43-unknown-reference/README.md) — expected error
- [Whitespace in a reference amount trims to empty](e43-whitespace-amount/README.md)

### E44 Missing payment amounts

- [An empty first deposit supplies no amount](e44-empty-deposit/README.md) — expected error
- [A withdrawal containing only spaces invalidates the report](e44-whitespace-withdrawal/README.md) — expected error
- [A lock cannot hide an absent deposit amount](e44-locked-deposit/README.md) — expected error

### E45 Fractional precision

- [Four fractional digits are valid](e45-four-places/README.md)
- [Redundant fractional zeros preserve the payment amount](e45-fifth-zero/README.md)
- [An extra nonzero digit could change withdrawal eligibility](e45-fifth-nonzero/README.md) — expected error
- [A nonzero digit between padding zeros still matters](e45-later-nonzero/README.md) — expected error

### E46 Decimal point syntax

- [A trailing point and a leading point both preserve the amount](e46-abbreviated-amounts/README.md)
- [A decimal point alone supplies no digits](e46-bare-point/README.md) — expected error
- [A second decimal point invalidates a withdrawal](e46-repeated-point/README.md) — expected error

### E47 Whitespace and thousandths

- [A third decimal digit makes the withdrawal affordable](e47-padded-type-and-thousandths/README.md)

### E48 Unfinished quoted fields

- [The reader returns an empty amount on the last chargeback](e48-reader-accepted-chargeback/README.md)

### E49 Unsupported operations

- [An unknown operation stops the file before a withdrawal](e49-unknown-operation/README.md) — expected error

### E50 Operation name case

- [A capital letter changes a recognized deposit into an unknown operation](e50-mixed-case-deposit/README.md) — expected error

### E51 Argument and stream failures

Check the executable with no path, two paths, a missing file, an input read failure and a closed output pipe. Verify [failure behavior](../../README.md#errors-and-output) at the process boundary. These cases depend on the invocation or stream, so they have no separate CSV pair.

### E52 Quiet success

Use every successful input above and below to check for a zero exit status and empty standard error. Include cases with an ignored reference or declined payment.

### E53 Signed decimal notation

- [A leading plus preserves the value of both payments](e53-explicit-plus/README.md)
- [An exponent is outside ordinary decimal notation](e53-exponent/README.md) — expected error
- [A quoted comma reaches amount validation](e53-quoted-grouping/README.md) — expected error
