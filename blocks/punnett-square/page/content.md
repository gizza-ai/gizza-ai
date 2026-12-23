## How to write a genotype

Give every gene two alleles. Use the same letters for both parents.

| Cross | Write | Meaning |
|---|---|---|
| One gene | `AA`, `Aa`, `aa` | Capital letter for the dominant allele |
| Two to four genes | `AaBb`, `AaBbCcDd` | The two alleles of a gene next to each other |
| Alleles that both show | `CRCR`, `CRCW`, `CWCW` | Gene C with the alleles R and W, both capitals |
| Gene on the X chromosome | `XHXh` and `XHY` | Mother with two X, father with X and Y |
| ABO blood group | `IAIA`, `IAi`, `IAIB`, `ii` | Groups A, A, AB and O |

You can also write superscripts, as in `X^H X^h` or `CᴿCᵂ`. Spaces do not matter, but capital and small letters do. The two parents can be in either order.

### Example

`Aa` and `Aa`, with the names `A=purple, a=white`, give this, followed by the square:

```
Aa × Aa
Phenotype ratio: 3:1
Genotype ratio: 1:2:1

Phenotype  Squares  Chance
purple      3 of 4     75%
white       1 of 4     25%

Genotype  Squares  Chance
AA         1 of 4     25%
Aa         2 of 4     50%
aa         1 of 4     25%
```

## Naming the traits

Write an allele, `=` and a name, with commas in between: `B=black, b=brown`. To give a mixed genotype its own look, name it with both letters: `RR=red, Rr=pink, rr=white`. This also works for one gene of several, so you can combine complete and incomplete dominance.

Without names, `A_` stands for `AA` or `Aa`. If two genotypes get the same name, they are counted as one phenotype. Blood groups are named automatically.

## Dominance

- **Automatic:** `Aa` looks like `AA`, unless you gave it its own name. Alleles written as in `CRCW` both show.
- **Complete:** `Aa` always looks like `AA`. This is not possible for `CRCW`, because the letters do not say which allele is dominant.
- **Incomplete or codominant:** `Aa` differs from `AA` and `aa`, for every gene. Both settings give the same numbers; they differ only in how the mixed form looks.

ABO blood groups always follow their own rule: A and B both show, and `i` is hidden by both.

## Limits

- At most 4 genes, which gives 256 squares, and at most one gene on the X chromosome.
- A genotype can have 100 characters, all names together 1,000 and one name 40.
- The genes must be inherited independently. Linked genes, genes that change the effect of another gene (epistasis), genotypes that do not survive, and genes on the Y chromosome are not calculated.
- `+` for the wild type and blood group letters such as `AO` are not accepted. Write `Ww` and `IAi` instead.
- The picture uses colors for up to 8 phenotypes.

## FAQ

<details>
<summary>What is the difference between a genotype and a phenotype ratio?</summary>

The genotype ratio counts the allele pairs, such as 1 AA : 2 Aa : 1 aa. The phenotype ratio counts what you can see. If A is dominant, AA and Aa look the same, so the same cross gives 3:1.

</details>

<details>
<summary>Does 25% mean that one of four children will have the trait?</summary>

No. It is the chance for each child separately. A family with four children can have none or several with the trait. The ratio only shows clearly in large numbers of offspring.

</details>

<details>
<summary>How do I read the result for a gene on the X chromosome?</summary>

Daughters and sons are listed separately. "Chance" is the part of all children, and "Within the sex" is the part of only the daughters or only the sons. For a mother who carries hemophilia and a healthy father, 25% of all children are affected, which is 50% of the sons.

</details>

<details>
<summary>How do I do a test cross?</summary>

Cross the unknown parent with one that has only recessive alleles. Try both options for the unknown parent: `Aa` and `aa` give 1:1, while `AA` and `aa` give only offspring with the dominant trait.

</details>

<details>
<summary>What if I only know the blood group of a parent?</summary>

Group O is always `ii` and group AB is always `IAIB`. Group A can be `IAIA` or `IAi`, and group B can be `IBIB` or `IBi`, so calculate both. Do not use the result to decide who a child's parents are: rare exceptions exist, and that needs a DNA test.

</details>
