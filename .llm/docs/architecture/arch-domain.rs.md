## Rust: domain building blocks

How the domain rule is written in Rust. The Kotlin companion is the reference: a line here differs from it only
where Rust cannot say the Kotlin form, and then it gives the Rust reason. The shapes the linter reports:
`domain-shape.rs.md`.

The examples sit in an unsplit sub-context crate, `modules/invoice`, so their items are `pub(crate)`, as Kotlin's
`internal JailInmate` is; in an `api` crate the same items are `pub` (`package-layout.rs.md`, Visibility).

- An entity and a value object are immutable `struct`s holding what the domain rule lists. What the model file
  holds, the derives, the one `impl` block and the trait `impl`s among it: `domain-shape.rs.md`, Model shape.
  Two things sit elsewhere, since `model` names no technology or framework type: a conversion from or to a
  technology representation, in the representation's file, and a framework's failure trait, in `error` (both
  below). A rule sits in `util` of the level that uses it, by its signature (`arch-domain.md`): a method of an
  `impl <Type>` block in `util/<type>_ext.rs`, `<Type>` the type a transition returns or the one model type
  among the other inputs; a free function in `util/<decision>.rs` when two or more inputs are model types. A
  state transition takes `self` and returns the new value, and no method of a model type takes `&mut self`
  (`domain-shape.rs.md`, Model shape).

  ```rust
  // invoice/model/invoice.rs
  #[derive(Debug, Clone, PartialEq, Eq, Hash)]
  pub(crate) struct Invoice {
      pub(crate) id: InvoiceId,
      pub(crate) total: Money,
      pub(crate) due_at: SystemTime,
      pub(crate) paid_at: Option<SystemTime>,
  }

  // invoice/util/invoice_ext.rs
  impl Invoice {
      pub(crate) fn is_paid(&self) -> bool {
          self.paid_at.is_some()
      }

      pub(crate) fn is_overdue(&self, now: SystemTime) -> bool {
          !self.is_paid() && now > self.due_at
      }

      pub(crate) fn settle(self, now: SystemTime) -> Invoice {
          Invoice {
              paid_at: Some(now),
              ..self
          }
      }
  }
  ```

  An inherent `impl` may sit in any module of the crate that declares the type (Reference, Implementations), so
  the `util` block is called the way a Kotlin extension is, `invoice.is_overdue(now)`, and like an extension it
  cannot read a private field (E0616). When another crate declares the type, the block is the one `impl` of a
  trait `<Type>Ext` declared in the same file: an inherent `impl` of another crate's type does not compile
  (E0116), and `…Ext` is Rust's name for such a trait (RFC 445).

- A typed identifier is a tuple struct over the primitive, `pub(crate) struct InvoiceId(pub(crate) Uuid)`; its
  derives and the other newtype forms: `domain-shape.rs.md`, Typed identifiers.
- A type with an invariant (a value object, an entity, an aggregate root) keeps its fields private: Rust has no
  read-only field, and only a private field stops a literal in another module from skipping the check (E0423 for
  the tuple form `Money(5)`, E0451 for a braced literal or a struct update). Its one check is
  `impl TryFrom<Raw> for Type` in its file, `Raw` the primitive or, for several fields, a plain-data `<Type>Parts`
  struct in `model`; `new` builds a value the code knows is valid, being `try_from` plus a panic and never a
  second copy of the check. The accessors, `new`, the serde form and the
  derives are `domain-shape.rs.md`, Invariants.
  `parse_<type>(raw)` in `util` checks the shape of a user's input (`domain-shape.rs.md`, Parsers).

  ```rust
  // invoice/model/money.rs
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
  #[serde(try_from = "i64")]
  pub(crate) struct Money(i64);

  impl Money {
      pub(crate) fn new(cents: i64) -> Self {
          Self::try_from(cents).unwrap_or_else(|error| panic!("{error}"))
      }

      pub(crate) fn cents(&self) -> i64 {
          self.0
      }
  }

  impl TryFrom<i64> for Money {
      type Error = MoneyError;

      fn try_from(cents: i64) -> Result<Self, Self::Error> {
          if cents < 0 {
              return Err(MoneyError::Negative { cents });
          }
          Ok(Self(cents))
      }
  }

  // invoice/util/money_parse.rs
  pub(crate) fn parse_money(raw: &str) -> Result<Money, MoneyError> {
      let Ok(cents) = raw.trim().parse::<i64>() else {
          return Err(MoneyError::NotANumber {
              raw: raw.to_owned(),
          });
      };
      Money::try_from(cents)
  }

  // invoice/model/payment_plan.rs, an aggregate root; its Parts struct is in payment_plan_parts.rs
  #[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
  #[serde(try_from = "PaymentPlanParts")]
  pub(crate) struct PaymentPlan {
      total: Money,
      installments: Vec<Money>,
  }

  impl PaymentPlan {
      fn total(&self) -> &Money {
          &self.total
      }

      fn installments(&self) -> &[Money] {
          &self.installments
      }
  }

  impl TryFrom<PaymentPlanParts> for PaymentPlan {
      type Error = PaymentPlanError;

      fn try_from(parts: PaymentPlanParts) -> Result<Self, Self::Error> {
          let paid_in: i64 = parts.installments.iter().map(Money::cents).sum();
          if paid_in != parts.total.cents() {
              return Err(PaymentPlanError::Mismatch { total: parts.total });
          }
          Ok(Self {
              total: parts.total,
              installments: parts.installments,
          })
      }
  }

  #[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
  pub(crate) struct PaymentPlanParts {
      pub(crate) total: Money,
      pub(crate) installments: Vec<Money>,
  }
  ```

- A sealed hierarchy is one `enum` in one file in `model`: the per-use-case results (`enum PayInvoiceResult`), the
  error families of the error-handling rule, the events of an aggregate. A struct that only its variants carry
  sits in its file.
- A use case is a `struct` (`invoice/usecase/pay_invoice_use_case.rs`; name and place: `arch-domain.md`, Use
  case). Besides `new`, its one public method is `invoke`, `async` when it
  awaits a contract. Kotlin's `operator fun invoke` has no stable Rust form, since implementing `FnOnce` for a
  struct is unstable (E0183, `fn_traits`), so the caller writes `pay_invoice_use_case.invoke(id).await` as Kotlin
  writes `.invoke(…)`. It is constructed by its unit's DI module and takes each contract through `new` as an
  `Arc<dyn Contract>` (`di-manual.rs.md`). It uses no platform crate (`domain-shape.rs.md`, Platform crates), so
  the platform is reached through a contract (`arch-package.md`, Contracts and implementations).

  ```rust
  // invoice/usecase/pay_invoice_use_case.rs
  pub(crate) struct PayInvoiceUseCase {
      invoice_repository: Arc<dyn InvoiceRepository>,
      clock: Arc<dyn Clock>,
  }

  impl PayInvoiceUseCase {
      pub(crate) fn new(
          invoice_repository: Arc<dyn InvoiceRepository>,
          clock: Arc<dyn Clock>,
      ) -> Self {
          Self {
              invoice_repository,
              clock,
          }
      }

      pub(crate) async fn invoke(&self, id: InvoiceId) -> PayInvoiceResult {
          let invoice = match self.invoice_repository.find_invoice(id).await {
              Ok(Some(invoice)) => invoice,
              Ok(None) => return PayInvoiceResult::NotFound,
              Err(error) => return PayInvoiceResult::Failed(error),
          };
          if invoice.is_paid() {
              return PayInvoiceResult::AlreadyPaid;
          }
          let paid = invoice.settle(self.clock.now());
          match self.invoice_repository.save_invoice(&paid).await {
              Ok(()) => PayInvoiceResult::Paid(paid),
              Err(error) => PayInvoiceResult::Failed(error),
          }
      }
  }
  ```

- A repository, like every contract in `api`, is a trait (`invoice/api/invoice_repository.rs`); its supertraits,
  its `async fn` methods and the `#[async_trait]` of the trait and its implementations are
  `domain-shape.rs.md`, Contracts. Implementations are `pub(crate)` structs in the technology module under the
  same concept (`invoice/file/file_invoice_repository.rs`); which are `pub`: `package-layout.rs.md`, Visibility.

  ```rust
  // invoice/api/invoice_repository.rs
  #[async_trait]
  pub(crate) trait InvoiceRepository: Send + Sync {
      async fn find_invoice(&self, id: InvoiceId) -> Result<Option<Invoice>, InvoiceError>;
      async fn save_invoice(&self, invoice: &Invoice) -> Result<(), InvoiceError>;
  }
  ```

- An aggregate factory with rules is `create_<aggregate>(…) -> Result<Aggregate, AggregateError>`: it checks
  what can fail and returns `Aggregate::try_from(…)`. The factory of a type that needs arguments known only when
  it is created is a trait `<Type>Factory` declared in the file of the type it builds (of the type's trait when
  it has one) and implemented by a DI module: Rust cannot declare a trait inside a type (Reference, Associated
  items). Its form is `domain-shape.rs.md`, Factories.
- A domain event is a `struct` (`InvoicePaid`), or a variant of an `enum` `<Subject>Event`. Its publisher
  contract hands it out as a stream, the standard library having no counterpart of Kotlin's `Flow`
  (`domain-shape.rs.md`, Contracts, gives the type).
- Contract or function (`arch-domain.md`, Domain service) is asked in the same order. A step of one struct's
  algorithm is a private associated function of its `impl`. Anything else:
  1. a trait in `api` when it needs I/O, a platform effect or state kept between calls;
  2. a trait in `api` with implementations in `policy`, `strategy` or `decorator` when a second policy chosen at
     runtime exists or arrives in the task, or when it opens an approved extension axis (`patterns.md`);
  3. a role class (`policy`, `strategy`, `pipeline`, `codec`, `parser`, `formatter`, `resolver`, `paginator`,
     `spec`, `builder` — `patterns.md`) when it is pure branching or multi-step logic exceeding the `util` limits
     (`>35` non-empty, non-comment lines, `>=4` non-trivial `match` arms, or `>6` non-trivial branches; pure
     one-line lookup `match` tables exempt);
  4. otherwise a short, pure function in `util`, a method of an `impl <Type>` block in `util/<type>_ext.rs` or a
     free function in `util`.
  A function that takes `now: SystemTime` as a parameter is pure (`invoice.is_overdue(now)` above); a struct
  that reads the time takes the project's `Clock` trait, below.
- Kotlin takes its clock from `kotlin.time.Clock` (`arch-domain.md`, Domain service). Rust's standard library has
  no clock trait, so a project that needs the time declares its own `Clock` trait with
  `fn now(&self) -> SystemTime`; where it lives and how its implementation is written: `time-api.rs.md`, Time
  crates and the system clock.
- `serde`'s `Serialize` and `Deserialize` derives are allowed on a model type, with `try_from` on a type with an
  invariant (above). A framework that takes a failure through a trait of its own gets that trait's `impl` in the
  `error` kind of its entry-point unit, so the error type in `model` names nothing of the framework. The crates a
  model, a use case and a domain contract never use: `domain-shape.rs.md`, Platform crates.
- A technology representation (`InvoiceRow`) converts to and from the model at its own edge, by `From` or
  `TryFrom` impls in its own file (API Guidelines C-CONV-TRAITS). When neither type is declared in that crate the
  orphan rule refuses the impl (E0117), and the conversion is a `to_<type>` method of a `<Type>Ext` trait in the
  `util` of the level that uses it.
