pub enum Expression {
    Literal(Box<Literal>),
    Boolean(BooleanLiteral),
    Null(Null),

    Identifier(Identifier),
    Column(Box<Column>),
    Table(Box<TableRef>),
    Star(Star),
    BracedWildcard(Box<Expression>),

    Select(Box<Select>),
    Union(Box<Union>),
    Intersect(Box<Intersect>),
    Except(Box<Except>),
    Subquery(Box<Subquery>),
    PipeOperator(Box<PipeOperator>),
    Pivot(Box<Pivot>),
    PivotAlias(Box<PivotAlias>),
    Unpivot(Box<Unpivot>),
    Values(Box<Values>),
    PreWhere(Box<PreWhere>),
    Stream(Box<Stream>),
    UsingData(Box<UsingData>),
    XmlNamespace(Box<XmlNamespace>),

    Insert(Box<Insert>),
    Update(Box<Update>),
    Delete(Box<Delete>),
    Copy(Box<CopyStmt>),
    Put(Box<PutStmt>),
    StageReference(Box<StageReference>),
    TryCatch(Box<TryCatch>),

    Alias(Box<Alias>),
    Cast(Box<Cast>),
    Collation(Box<CollationExpr>),
    Case(Box<Case>),

    And(Box<BinaryOp>),
    Or(Box<BinaryOp>),
    Add(Box<BinaryOp>),
    Sub(Box<BinaryOp>),
    Mul(Box<BinaryOp>),
    Div(Box<BinaryOp>),
    Mod(Box<BinaryOp>),
    Eq(Box<BinaryOp>),
    Neq(Box<BinaryOp>),
    Lt(Box<BinaryOp>),
    Lte(Box<BinaryOp>),
    Gt(Box<BinaryOp>),
    Gte(Box<BinaryOp>),
    Like(Box<LikeOp>),
    ILike(Box<LikeOp>),
    Match(Box<BinaryOp>),
    BitwiseAnd(Box<BinaryOp>),
    BitwiseOr(Box<BinaryOp>),
    BitwiseXor(Box<BinaryOp>),
    Concat(Box<BinaryOp>),
    Adjacent(Box<BinaryOp>),  
    TsMatch(Box<BinaryOp>),   
    PropertyEQ(Box<BinaryOp>),

    ArrayContainsAll(Box<BinaryOp>),
    ArrayContainedBy(Box<BinaryOp>),
    ArrayOverlaps(Box<BinaryOp>),   
    JSONBContainsAllTopKeys(Box<BinaryOp>),
    JSONBContainsAnyTopKeys(Box<BinaryOp>),
    JSONBDeleteAtPath(Box<BinaryOp>),
    ExtendsLeft(Box<BinaryOp>),     
    ExtendsRight(Box<BinaryOp>),    

    Not(Box<UnaryOp>),
    Neg(Box<UnaryOp>),
    BitwiseNot(Box<UnaryOp>),

    In(Box<In>),
    Between(Box<Between>),
    IsNull(Box<IsNull>),
    IsTrue(Box<IsTrueFalse>),
    IsFalse(Box<IsTrueFalse>),
    IsJson(Box<IsJson>),
    Is(Box<BinaryOp>),
    Exists(Box<Exists>),
    MemberOf(Box<BinaryOp>),

    Function(Box<Function>),
    AggregateFunction(Box<AggregateFunction>),
    WindowFunction(Box<WindowFunction>),

    From(Box<From>),
    Join(Box<Join>),
    JoinedTable(Box<JoinedTable>),
    Where(Box<Where>),
    GroupBy(Box<GroupBy>),
    Having(Box<Having>),
    OrderBy(Box<OrderBy>),
    Limit(Box<Limit>),
    Offset(Box<Offset>),
    Qualify(Box<Qualify>),
    With(Box<With>),
    Cte(Box<Cte>),
    DistributeBy(Box<DistributeBy>),
    ClusterBy(Box<ClusterBy>),
    SortBy(Box<SortBy>),
    LateralView(Box<LateralView>),
    Hint(Box<Hint>),
    Pseudocolumn(Pseudocolumn),

    Connect(Box<Connect>),
    Prior(Box<Prior>),
    ConnectByRoot(Box<ConnectByRoot>),

    MatchRecognize(Box<MatchRecognize>),

    Ordered(Box<Ordered>),

    Window(Box<WindowSpec>),
    Over(Box<Over>),
    WithinGroup(Box<WithinGroup>),

    DataType(DataType),

    Array(Box<Array>),
    Struct(Box<Struct>),
    Tuple(Box<Tuple>),

    Interval(Box<Interval>),

    ConcatWs(Box<ConcatWs>),
    Substring(Box<SubstringFunc>),
    Upper(Box<UnaryFunc>),
    Lower(Box<UnaryFunc>),
    Length(Box<UnaryFunc>),
    Trim(Box<TrimFunc>),
    LTrim(Box<UnaryFunc>),
    RTrim(Box<UnaryFunc>),
    Replace(Box<ReplaceFunc>),
    Reverse(Box<UnaryFunc>),
    Left(Box<LeftRightFunc>),
    Right(Box<LeftRightFunc>),
    Repeat(Box<RepeatFunc>),
    Lpad(Box<PadFunc>),
    Rpad(Box<PadFunc>),
    Split(Box<SplitFunc>),
    RegexpLike(Box<RegexpFunc>),
    RegexpReplace(Box<RegexpReplaceFunc>),
    RegexpExtract(Box<RegexpExtractFunc>),
    Overlay(Box<OverlayFunc>),

    Abs(Box<UnaryFunc>),
    Round(Box<RoundFunc>),
    Floor(Box<FloorFunc>),
    Ceil(Box<CeilFunc>),
    Power(Box<BinaryFunc>),
    Sqrt(Box<UnaryFunc>),
    Cbrt(Box<UnaryFunc>),
    Ln(Box<UnaryFunc>),
    Log(Box<LogFunc>),
    Exp(Box<UnaryFunc>),
    Sign(Box<UnaryFunc>),
    Greatest(Box<VarArgFunc>),
    Least(Box<VarArgFunc>),

    CurrentDate(CurrentDate),
    CurrentTime(CurrentTime),
    CurrentTimestamp(CurrentTimestamp),
    CurrentTimestampLTZ(CurrentTimestampLTZ),
    AtTimeZone(Box<AtTimeZone>),
    DateAdd(Box<DateAddFunc>),
    DateSub(Box<DateAddFunc>),
    DateDiff(Box<DateDiffFunc>),
    DateTrunc(Box<DateTruncFunc>),
    Extract(Box<ExtractFunc>),
    ToDate(Box<ToDateFunc>),
    ToTimestamp(Box<ToTimestampFunc>),
    Date(Box<UnaryFunc>),
    Time(Box<UnaryFunc>),
    DateFromUnixDate(Box<UnaryFunc>),
    UnixDate(Box<UnaryFunc>),
    UnixSeconds(Box<UnaryFunc>),
    UnixMillis(Box<UnaryFunc>),
    UnixMicros(Box<UnaryFunc>),
    UnixToTimeStr(Box<BinaryFunc>),
    TimeStrToDate(Box<UnaryFunc>),
    DateToDi(Box<UnaryFunc>),
    DiToDate(Box<UnaryFunc>),
    TsOrDiToDi(Box<UnaryFunc>),
    TsOrDsToDatetime(Box<UnaryFunc>),
    TsOrDsToTimestamp(Box<UnaryFunc>),
    YearOfWeek(Box<UnaryFunc>),
    YearOfWeekIso(Box<UnaryFunc>),

    Coalesce(Box<VarArgFunc>),
    NullIf(Box<BinaryFunc>),
    IfFunc(Box<IfFunc>),
    IfNull(Box<BinaryFunc>),
    Nvl(Box<BinaryFunc>),
    Nvl2(Box<Nvl2Func>),

    TryCast(Box<Cast>),
    SafeCast(Box<Cast>),

    Count(Box<CountFunc>),
    Sum(Box<AggFunc>),
    Avg(Box<AggFunc>),
    Min(Box<AggFunc>),
    Max(Box<AggFunc>),
    GroupConcat(Box<GroupConcatFunc>),
    StringAgg(Box<StringAggFunc>),
    ListAgg(Box<ListAggFunc>),
    ArrayAgg(Box<AggFunc>),
    CountIf(Box<AggFunc>),
    SumIf(Box<SumIfFunc>),
    Stddev(Box<AggFunc>),
    StddevPop(Box<AggFunc>),
    StddevSamp(Box<AggFunc>),
    Variance(Box<AggFunc>),
    VarPop(Box<AggFunc>),
    VarSamp(Box<AggFunc>),
    Median(Box<AggFunc>),
    Mode(Box<AggFunc>),
    First(Box<AggFunc>),
    Last(Box<AggFunc>),
    AnyValue(Box<AggFunc>),
    ApproxDistinct(Box<AggFunc>),
    ApproxCountDistinct(Box<AggFunc>),
    ApproxPercentile(Box<ApproxPercentileFunc>),
    Percentile(Box<PercentileFunc>),
    LogicalAnd(Box<AggFunc>),
    LogicalOr(Box<AggFunc>),
    Skewness(Box<AggFunc>),
    BitwiseCount(Box<UnaryFunc>),
    ArrayConcatAgg(Box<AggFunc>),
    ArrayUniqueAgg(Box<AggFunc>),
    BoolXorAgg(Box<AggFunc>),

    RowNumber(RowNumber),
    Rank(Rank),
    DenseRank(DenseRank),
    NTile(Box<NTileFunc>),
    Lead(Box<LeadLagFunc>),
    Lag(Box<LeadLagFunc>),
    FirstValue(Box<ValueFunc>),
    LastValue(Box<ValueFunc>),
    NthValue(Box<NthValueFunc>),
    PercentRank(PercentRank),
    CumeDist(CumeDist),
    PercentileCont(Box<PercentileFunc>),
    PercentileDisc(Box<PercentileFunc>),

    Contains(Box<BinaryFunc>),
    StartsWith(Box<BinaryFunc>),
    EndsWith(Box<BinaryFunc>),
    Position(Box<PositionFunc>),
    Initcap(Box<UnaryFunc>),
    Ascii(Box<UnaryFunc>),
    Chr(Box<UnaryFunc>),
    CharFunc(Box<CharFunc>),
    Soundex(Box<UnaryFunc>),
    Levenshtein(Box<BinaryFunc>),
    ByteLength(Box<UnaryFunc>),
    Hex(Box<UnaryFunc>),
    LowerHex(Box<UnaryFunc>),
    Unicode(Box<UnaryFunc>),

    ModFunc(Box<BinaryFunc>),
    Random(Random),
    Rand(Box<Rand>),
    TruncFunc(Box<TruncateFunc>),
    Pi(Pi),
    Radians(Box<UnaryFunc>),
    Degrees(Box<UnaryFunc>),
    Sin(Box<UnaryFunc>),
    Cos(Box<UnaryFunc>),
    Tan(Box<UnaryFunc>),
    Asin(Box<UnaryFunc>),
    Acos(Box<UnaryFunc>),
    Atan(Box<UnaryFunc>),
    Atan2(Box<BinaryFunc>),
    IsNan(Box<UnaryFunc>),
    IsInf(Box<UnaryFunc>),
    IntDiv(Box<BinaryFunc>),

    Decode(Box<DecodeFunc>),

    DateFormat(Box<DateFormatFunc>),
    FormatDate(Box<DateFormatFunc>),
    Year(Box<UnaryFunc>),
    Month(Box<UnaryFunc>),
    Day(Box<UnaryFunc>),
    Hour(Box<UnaryFunc>),
    Minute(Box<UnaryFunc>),
    Second(Box<UnaryFunc>),
    DayOfWeek(Box<UnaryFunc>),
    DayOfWeekIso(Box<UnaryFunc>),
    DayOfMonth(Box<UnaryFunc>),
    DayOfYear(Box<UnaryFunc>),
    WeekOfYear(Box<UnaryFunc>),
    Quarter(Box<UnaryFunc>),
    AddMonths(Box<BinaryFunc>),
    MonthsBetween(Box<BinaryFunc>),
    LastDay(Box<LastDayFunc>),
    NextDay(Box<BinaryFunc>),
    Epoch(Box<UnaryFunc>),
    EpochMs(Box<UnaryFunc>),
    FromUnixtime(Box<FromUnixtimeFunc>),
    UnixTimestamp(Box<UnixTimestampFunc>),
    MakeDate(Box<MakeDateFunc>),
    MakeTimestamp(Box<MakeTimestampFunc>),
    TimestampTrunc(Box<DateTruncFunc>),
    TimeStrToUnix(Box<UnaryFunc>),

    SessionUser(SessionUser),

    SHA(Box<UnaryFunc>),
    SHA1Digest(Box<UnaryFunc>),

    TimeToUnix(Box<UnaryFunc>),

    ArrayFunc(Box<ArrayConstructor>),
    ArrayLength(Box<UnaryFunc>),
    ArraySize(Box<UnaryFunc>),
    Cardinality(Box<UnaryFunc>),
    ArrayContains(Box<BinaryFunc>),
    ArrayPosition(Box<BinaryFunc>),
    ArrayAppend(Box<BinaryFunc>),
    ArrayPrepend(Box<BinaryFunc>),
    ArrayConcat(Box<VarArgFunc>),
    ArraySort(Box<ArraySortFunc>),
    ArrayReverse(Box<UnaryFunc>),
    ArrayDistinct(Box<UnaryFunc>),
    ArrayJoin(Box<ArrayJoinFunc>),
    ArrayToString(Box<ArrayJoinFunc>),
    Unnest(Box<UnnestFunc>),
    Explode(Box<UnaryFunc>),
    ExplodeOuter(Box<UnaryFunc>),
    ArrayFilter(Box<ArrayFilterFunc>),
    ArrayTransform(Box<ArrayTransformFunc>),
    ArrayFlatten(Box<UnaryFunc>),
    ArrayCompact(Box<UnaryFunc>),
    ArrayIntersect(Box<VarArgFunc>),
    ArrayUnion(Box<BinaryFunc>),
    ArrayExcept(Box<BinaryFunc>),
    ArrayRemove(Box<BinaryFunc>),
    ArrayZip(Box<VarArgFunc>),
    Sequence(Box<SequenceFunc>),
    Generate(Box<SequenceFunc>),
    ExplodingGenerateSeries(Box<SequenceFunc>),
    ToArray(Box<UnaryFunc>),
    StarMap(Box<BinaryFunc>),

    StructFunc(Box<StructConstructor>),
    StructExtract(Box<StructExtractFunc>),
    NamedStruct(Box<NamedStructFunc>),

    MapFunc(Box<MapConstructor>),
    MapFromEntries(Box<UnaryFunc>),
    MapFromArrays(Box<BinaryFunc>),
    MapKeys(Box<UnaryFunc>),
    MapValues(Box<UnaryFunc>),
    MapContainsKey(Box<BinaryFunc>),
    MapConcat(Box<VarArgFunc>),
    ElementAt(Box<BinaryFunc>),
    TransformKeys(Box<TransformFunc>),
    TransformValues(Box<TransformFunc>),

    FunctionEmits(Box<FunctionEmits>),

    JsonExtract(Box<JsonExtractFunc>),
    JsonExtractScalar(Box<JsonExtractFunc>),
    JsonExtractPath(Box<JsonPathFunc>),
    JsonArray(Box<VarArgFunc>),
    JsonObject(Box<JsonObjectFunc>),
    JsonQuery(Box<JsonExtractFunc>),
    JsonValue(Box<JsonExtractFunc>),
    JsonArrayLength(Box<UnaryFunc>),
    JsonKeys(Box<UnaryFunc>),
    JsonType(Box<UnaryFunc>),
    ParseJson(Box<UnaryFunc>),
    ToJson(Box<UnaryFunc>),
    JsonSet(Box<JsonModifyFunc>),
    JsonInsert(Box<JsonModifyFunc>),
    JsonRemove(Box<JsonPathFunc>),
    JsonMergePatch(Box<BinaryFunc>),
    JsonArrayAgg(Box<JsonArrayAggFunc>),
    JsonObjectAgg(Box<JsonObjectAggFunc>),

    Convert(Box<ConvertFunc>),
    Typeof(Box<UnaryFunc>),

    Lambda(Box<LambdaExpr>),
    Parameter(Box<Parameter>),
    Placeholder(Placeholder),
    NamedArgument(Box<NamedArgument>),
    TableArgument(Box<TableArgument>),
    SqlComment(Box<SqlComment>),

    NullSafeEq(Box<BinaryOp>),
    NullSafeNeq(Box<BinaryOp>),
    Glob(Box<BinaryOp>),
    SimilarTo(Box<SimilarToExpr>),
    Any(Box<QuantifiedExpr>),
    All(Box<QuantifiedExpr>),
    Overlaps(Box<OverlapsExpr>),

    BitwiseLeftShift(Box<BinaryOp>),
    BitwiseRightShift(Box<BinaryOp>),
    BitwiseAndAgg(Box<AggFunc>),
    BitwiseOrAgg(Box<AggFunc>),
    BitwiseXorAgg(Box<AggFunc>),

    Subscript(Box<Subscript>),
    Dot(Box<DotAccess>),
    MethodCall(Box<MethodCall>),
    ArraySlice(Box<ArraySlice>),

    CreateTable(Box<CreateTable>),
    DropTable(Box<DropTable>),
    Undrop(Box<Undrop>),
    AlterTable(Box<AlterTable>),
    SplitTable(Box<SplitTable>),
    FlashbackTable(Box<FlashbackTable>),
    CreateIndex(Box<CreateIndex>),
    DropIndex(Box<DropIndex>),
    CreateView(Box<CreateView>),
    DropView(Box<DropView>),
    AlterView(Box<AlterView>),
    AlterIndex(Box<AlterIndex>),
    Truncate(Box<Truncate>),
    Use(Box<Use>),
    Cache(Box<Cache>),
    Uncache(Box<Uncache>),
    LoadData(Box<LoadData>),
    Pragma(Box<Pragma>),
    Grant(Box<Grant>),
    Revoke(Box<Revoke>),
    Comment(Box<Comment>),
    SetStatement(Box<SetStatement>),
    CreateSchema(Box<CreateSchema>),
    DropSchema(Box<DropSchema>),
    DropNamespace(Box<DropNamespace>),
    CreateDatabase(Box<CreateDatabase>),
    DropDatabase(Box<DropDatabase>),
    CreateFunction(Box<CreateFunction>),
    DropFunction(Box<DropFunction>),
    CreateProcedure(Box<CreateProcedure>),
    DropProcedure(Box<DropProcedure>),
    CreateSequence(Box<CreateSequence>),
    CreateSynonym(Box<CreateSynonym>),
    DropSequence(Box<DropSequence>),
    AlterSequence(Box<AlterSequence>),
    CreateTrigger(Box<CreateTrigger>),
    DropTrigger(Box<DropTrigger>),
    CreateType(Box<CreateType>),
    DropType(Box<DropType>),
    Describe(Box<Describe>),
    Show(Box<Show>),

    Command(Box<Command>),
    Kill(Box<Kill>),
    Prepare(Box<PrepareStatement>),
    Execute(Box<ExecuteStatement>),

    CreateTask(Box<CreateTask>),

    Raw(Raw),

    Paren(Box<Paren>),

    Annotated(Box<Annotated>),

    Refresh(Box<Refresh>),
    LockingStatement(Box<LockingStatement>),
    SequenceProperties(Box<SequenceProperties>),
    TruncateTable(Box<TruncateTable>),
    Clone(Box<Clone>),
    Attach(Box<Attach>),
    Detach(Box<Detach>),
    Install(Box<Install>),
    Summarize(Box<Summarize>),
    Declare(Box<Declare>),
    DeclareItem(Box<DeclareItem>),
    Set(Box<Set>),
    Heredoc(Box<Heredoc>),
    SetItem(Box<SetItem>),
    QueryBand(Box<QueryBand>),
    RecursiveWithSearch(Box<RecursiveWithSearch>),
    ProjectionDef(Box<ProjectionDef>),
    TableAlias(Box<TableAlias>),
    ByteString(Box<ByteString>),
    HexStringExpr(Box<HexStringExpr>),
    UnicodeString(Box<UnicodeString>),
    ColumnPosition(Box<ColumnPosition>),
    ColumnDef(Box<ColumnDef>),
    AlterColumn(Box<AlterColumn>),
    AlterSortKey(Box<AlterSortKey>),
    AlterSet(Box<AlterSet>),
    RenameColumn(Box<RenameColumn>),
    Comprehension(Box<Comprehension>),
    MergeTreeTTLAction(Box<MergeTreeTTLAction>),
    MergeTreeTTL(Box<MergeTreeTTL>),
    IndexConstraintOption(Box<IndexConstraintOption>),
    ColumnConstraint(Box<ColumnConstraint>),
    PeriodForSystemTimeConstraint(Box<PeriodForSystemTimeConstraint>),
    CaseSpecificColumnConstraint(Box<CaseSpecificColumnConstraint>),
    CharacterSetColumnConstraint(Box<CharacterSetColumnConstraint>),
    CheckColumnConstraint(Box<CheckColumnConstraint>),
    AssumeColumnConstraint(Box<AssumeColumnConstraint>),
    CompressColumnConstraint(Box<CompressColumnConstraint>),
    DateFormatColumnConstraint(Box<DateFormatColumnConstraint>),
    EphemeralColumnConstraint(Box<EphemeralColumnConstraint>),
    WithOperator(Box<WithOperator>),
    GeneratedAsIdentityColumnConstraint(Box<GeneratedAsIdentityColumnConstraint>),
    AutoIncrementColumnConstraint(AutoIncrementColumnConstraint),
    CommentColumnConstraint(CommentColumnConstraint),
    GeneratedAsRowColumnConstraint(Box<GeneratedAsRowColumnConstraint>),
    IndexColumnConstraint(Box<IndexColumnConstraint>),
    MaskingPolicyColumnConstraint(Box<MaskingPolicyColumnConstraint>),
    NotNullColumnConstraint(Box<NotNullColumnConstraint>),
    PrimaryKeyColumnConstraint(Box<PrimaryKeyColumnConstraint>),
    UniqueColumnConstraint(Box<UniqueColumnConstraint>),
    WatermarkColumnConstraint(Box<WatermarkColumnConstraint>),
    ComputedColumnConstraint(Box<ComputedColumnConstraint>),
    InOutColumnConstraint(Box<InOutColumnConstraint>),
    DefaultColumnConstraint(Box<DefaultColumnConstraint>),
    PathColumnConstraint(Box<PathColumnConstraint>),
    Constraint(Box<Constraint>),
    Export(Box<Export>),
    Filter(Box<Filter>),
    Changes(Box<Changes>),
    CopyParameter(Box<CopyParameter>),
    Credentials(Box<Credentials>),
    Directory(Box<Directory>),
    ForeignKey(Box<ForeignKey>),
    ColumnPrefix(Box<ColumnPrefix>),
    PrimaryKey(Box<PrimaryKey>),
    IntoClause(Box<IntoClause>),
    JoinHint(Box<JoinHint>),
    Opclass(Box<Opclass>),
    Index(Box<Index>),
    IndexParameters(Box<IndexParameters>),
    ConditionalInsert(Box<ConditionalInsert>),
    MultitableInserts(Box<MultitableInserts>),
    OnConflict(Box<OnConflict>),
    OnCondition(Box<OnCondition>),
    Returning(Box<Returning>),
    Introducer(Box<Introducer>),
    PartitionRange(Box<PartitionRange>),
    Fetch(Box<Fetch>),
    Group(Box<Group>),
    Cube(Box<Cube>),
    Rollup(Box<Rollup>),
    GroupingSets(Box<GroupingSets>),
    LimitOptions(Box<LimitOptions>),
    Lateral(Box<Lateral>),
    TableFromRows(Box<TableFromRows>),
    RowsFrom(Box<RowsFrom>),
    MatchRecognizeMeasure(Box<MatchRecognizeMeasure>),
    WithFill(Box<WithFill>),
    Property(Box<Property>),
    GrantPrivilege(Box<GrantPrivilege>),
    GrantPrincipal(Box<GrantPrincipal>),
    AllowedValuesProperty(Box<AllowedValuesProperty>),
    AlgorithmProperty(Box<AlgorithmProperty>),
    AutoIncrementProperty(Box<AutoIncrementProperty>),
    AutoRefreshProperty(Box<AutoRefreshProperty>),
    BackupProperty(Box<BackupProperty>),
    BuildProperty(Box<BuildProperty>),
    BlockCompressionProperty(Box<BlockCompressionProperty>),
    CharacterSetProperty(Box<CharacterSetProperty>),
    ChecksumProperty(Box<ChecksumProperty>),
    CollateProperty(Box<CollateProperty>),
    DataBlocksizeProperty(Box<DataBlocksizeProperty>),
    DataDeletionProperty(Box<DataDeletionProperty>),
    DefinerProperty(Box<DefinerProperty>),
    DistKeyProperty(Box<DistKeyProperty>),
    DistributedByProperty(Box<DistributedByProperty>),
    DistStyleProperty(Box<DistStyleProperty>),
    DuplicateKeyProperty(Box<DuplicateKeyProperty>),
    EngineProperty(Box<EngineProperty>),
    ToTableProperty(Box<ToTableProperty>),
    ExecuteAsProperty(Box<ExecuteAsProperty>),
    ExternalProperty(Box<ExternalProperty>),
    FallbackProperty(Box<FallbackProperty>),
    FileFormatProperty(Box<FileFormatProperty>),
    CredentialsProperty(Box<CredentialsProperty>),
    FreespaceProperty(Box<FreespaceProperty>),
    InheritsProperty(Box<InheritsProperty>),
    InputModelProperty(Box<InputModelProperty>),
    OutputModelProperty(Box<OutputModelProperty>),
    IsolatedLoadingProperty(Box<IsolatedLoadingProperty>),
    JournalProperty(Box<JournalProperty>),
    LanguageProperty(Box<LanguageProperty>),
    EnviromentProperty(Box<EnviromentProperty>),
    ClusteredByProperty(Box<ClusteredByProperty>),
    DictProperty(Box<DictProperty>),
    DictRange(Box<DictRange>),
    OnCluster(Box<OnCluster>),
    LikeProperty(Box<LikeProperty>),
    LocationProperty(Box<LocationProperty>),
    LockProperty(Box<LockProperty>),
    LockingProperty(Box<LockingProperty>),
    LogProperty(Box<LogProperty>),
    MaterializedProperty(Box<MaterializedProperty>),
    MergeBlockRatioProperty(Box<MergeBlockRatioProperty>),
    OnProperty(Box<OnProperty>),
    OnCommitProperty(Box<OnCommitProperty>),
    PartitionedByProperty(Box<PartitionedByProperty>),
    PartitionByProperty(Box<PartitionByProperty>),
    PartitionedByBucket(Box<PartitionedByBucket>),
    ClusterByColumnsProperty(Box<ClusterByColumnsProperty>),
    PartitionByTruncate(Box<PartitionByTruncate>),
    PartitionByRangeProperty(Box<PartitionByRangeProperty>),
    PartitionByRangePropertyDynamic(Box<PartitionByRangePropertyDynamic>),
    PartitionByListProperty(Box<PartitionByListProperty>),
    PartitionList(Box<PartitionList>),
    Partition(Box<Partition>),
    RefreshTriggerProperty(Box<RefreshTriggerProperty>),
    UniqueKeyProperty(Box<UniqueKeyProperty>),
    RollupProperty(Box<RollupProperty>),
    PartitionBoundSpec(Box<PartitionBoundSpec>),
    PartitionedOfProperty(Box<PartitionedOfProperty>),
    RemoteWithConnectionModelProperty(Box<RemoteWithConnectionModelProperty>),
    ReturnsProperty(Box<ReturnsProperty>),
    RowFormatProperty(Box<RowFormatProperty>),
    RowFormatDelimitedProperty(Box<RowFormatDelimitedProperty>),
    QueryTransform(Box<QueryTransform>),
    SampleProperty(Box<SampleProperty>),
    SecurityProperty(Box<SecurityProperty>),
    SchemaCommentProperty(Box<SchemaCommentProperty>),
    SemanticView(Box<SemanticView>),
    SetProperty(Box<SetProperty>),
    SharingProperty(Box<SharingProperty>),
    SetConfigProperty(Box<SetConfigProperty>),
    SettingsProperty(Box<SettingsProperty>),
    SortKeyProperty(Box<SortKeyProperty>),
    SqlReadWriteProperty(Box<SqlReadWriteProperty>),
    SqlSecurityProperty(Box<SqlSecurityProperty>),
    StabilityProperty(Box<StabilityProperty>),
    StorageHandlerProperty(Box<StorageHandlerProperty>),
    TemporaryProperty(Box<TemporaryProperty>),
    Tags(Box<Tags>),
    TransformModelProperty(Box<TransformModelProperty>),
    TransientProperty(Box<TransientProperty>),
    UsingTemplateProperty(Box<UsingTemplateProperty>),
    ViewAttributeProperty(Box<ViewAttributeProperty>),
    VolatileProperty(Box<VolatileProperty>),
    WithDataProperty(Box<WithDataProperty>),
    WithJournalTableProperty(Box<WithJournalTableProperty>),
    WithSchemaBindingProperty(Box<WithSchemaBindingProperty>),
    WithSystemVersioningProperty(Box<WithSystemVersioningProperty>),
    WithProcedureOptions(Box<WithProcedureOptions>),
    EncodeProperty(Box<EncodeProperty>),
    IncludeProperty(Box<IncludeProperty>),
    Properties(Box<Properties>),
    OptionsProperty(Box<OptionsProperty>),
    InputOutputFormat(Box<InputOutputFormat>),
    Reference(Box<Reference>),
    QueryOption(Box<QueryOption>),
    WithTableHint(Box<WithTableHint>),
    IndexTableHint(Box<IndexTableHint>),
    HistoricalData(Box<HistoricalData>),
    Get(Box<Get>),
    SetOperation(Box<SetOperation>),
    Var(Box<Var>),
    Variadic(Box<Variadic>),
    Version(Box<Version>),
    Schema(Box<Schema>),
    Lock(Box<Lock>),
    TableSample(Box<TableSample>),
    Tag(Box<Tag>),
    UnpivotColumns(Box<UnpivotColumns>),
    WindowSpec(Box<WindowSpec>),
    SessionParameter(Box<SessionParameter>),
    PseudoType(Box<PseudoType>),
    ObjectIdentifier(Box<ObjectIdentifier>),
    Transaction(Box<Transaction>),
    Commit(Box<Commit>),
    Rollback(Box<Rollback>),
    AlterSession(Box<AlterSession>),
    Analyze(Box<Analyze>),
    AnalyzeStatistics(Box<AnalyzeStatistics>),
    AnalyzeHistogram(Box<AnalyzeHistogram>),
    AnalyzeSample(Box<AnalyzeSample>),
    AnalyzeListChainedRows(Box<AnalyzeListChainedRows>),
    AnalyzeDelete(Box<AnalyzeDelete>),
    AnalyzeWith(Box<AnalyzeWith>),
    AnalyzeValidate(Box<AnalyzeValidate>),
    AddPartition(Box<AddPartition>),
    AttachOption(Box<AttachOption>),
    DropPartition(Box<DropPartition>),
    ReplacePartition(Box<ReplacePartition>),
    DPipe(Box<DPipe>),
    Operator(Box<Operator>),
    PivotAny(Box<PivotAny>),
    Aliases(Box<Aliases>),
    AtIndex(Box<AtIndex>),
    FromTimeZone(Box<FromTimeZone>),
    FormatPhrase(Box<FormatPhrase>),
    ForIn(Box<ForIn>),
    TimeUnit(Box<TimeUnit>),
    IntervalOp(Box<IntervalOp>),
    IntervalSpan(Box<IntervalSpan>),
    HavingMax(Box<HavingMax>),
    CosineDistance(Box<CosineDistance>),
    DotProduct(Box<DotProduct>),
    EuclideanDistance(Box<EuclideanDistance>),
    ManhattanDistance(Box<ManhattanDistance>),
    JarowinklerSimilarity(Box<JarowinklerSimilarity>),
    Booland(Box<Booland>),
    Boolor(Box<Boolor>),
    ParameterizedAgg(Box<ParameterizedAgg>),
    ArgMax(Box<ArgMax>),
    ArgMin(Box<ArgMin>),
    ApproxTopK(Box<ApproxTopK>),
    ApproxTopKAccumulate(Box<ApproxTopKAccumulate>),
    ApproxTopKCombine(Box<ApproxTopKCombine>),
    ApproxTopKEstimate(Box<ApproxTopKEstimate>),
    ApproxTopSum(Box<ApproxTopSum>),
    ApproxQuantiles(Box<ApproxQuantiles>),
    Minhash(Box<Minhash>),
    FarmFingerprint(Box<FarmFingerprint>),
    Float64(Box<Float64>),
    Transform(Box<Transform>),
    Translate(Box<Translate>),
    Grouping(Box<Grouping>),
    GroupingId(Box<GroupingId>),
    Anonymous(Box<Anonymous>),
    AnonymousAggFunc(Box<AnonymousAggFunc>),
    CombinedAggFunc(Box<CombinedAggFunc>),
    CombinedParameterizedAgg(Box<CombinedParameterizedAgg>),
    HashAgg(Box<HashAgg>),
    Hll(Box<Hll>),
    Apply(Box<Apply>),
    ToBoolean(Box<ToBoolean>),
    List(Box<List>),
    ToMap(Box<ToMap>),
    Pad(Box<Pad>),
    ToChar(Box<ToChar>),
    ToNumber(Box<ToNumber>),
    ToDouble(Box<ToDouble>),
    Int64(Box<UnaryFunc>),
    StringFunc(Box<StringFunc>),
    ToDecfloat(Box<ToDecfloat>),
    TryToDecfloat(Box<TryToDecfloat>),
    ToFile(Box<ToFile>),
    Columns(Box<Columns>),
    ConvertToCharset(Box<ConvertToCharset>),
    ConvertTimezone(Box<ConvertTimezone>),
    GenerateSeries(Box<GenerateSeries>),
    AIAgg(Box<AIAgg>),
    AIClassify(Box<AIClassify>),
    ArrayAll(Box<ArrayAll>),
    ArrayAny(Box<ArrayAny>),
    ArrayConstructCompact(Box<ArrayConstructCompact>),
    StPoint(Box<StPoint>),
    StDistance(Box<StDistance>),
    StringToArray(Box<StringToArray>),
    ArraySum(Box<ArraySum>),
    ObjectAgg(Box<ObjectAgg>),
    CastToStrType(Box<CastToStrType>),
    CheckJson(Box<CheckJson>),
    CheckXml(Box<CheckXml>),
    TranslateCharacters(Box<TranslateCharacters>),
    CurrentSchemas(Box<CurrentSchemas>),
    CurrentDatetime(Box<CurrentDatetime>),
    Localtime(Box<Localtime>),
    Localtimestamp(Box<Localtimestamp>),
    Systimestamp(Box<Systimestamp>),
    CurrentSchema(Box<CurrentSchema>),
    CurrentUser(Box<CurrentUser>),
    UtcTime(Box<UtcTime>),
    UtcTimestamp(Box<UtcTimestamp>),
    Timestamp(Box<TimestampFunc>),
    DateBin(Box<DateBin>),
    Datetime(Box<Datetime>),
    DatetimeAdd(Box<DatetimeAdd>),
    DatetimeSub(Box<DatetimeSub>),
    DatetimeDiff(Box<DatetimeDiff>),
    DatetimeTrunc(Box<DatetimeTrunc>),
    Dayname(Box<Dayname>),
    MakeInterval(Box<MakeInterval>),
    PreviousDay(Box<PreviousDay>),
    Elt(Box<Elt>),
    TimestampAdd(Box<TimestampAdd>),
    TimestampSub(Box<TimestampSub>),
    TimestampDiff(Box<TimestampDiff>),
    TimeSlice(Box<TimeSlice>),
    TimeAdd(Box<TimeAdd>),
    TimeSub(Box<TimeSub>),
    TimeDiff(Box<TimeDiff>),
    TimeTrunc(Box<TimeTrunc>),
    DateFromParts(Box<DateFromParts>),
    TimeFromParts(Box<TimeFromParts>),
    DecodeCase(Box<DecodeCase>),
    Decrypt(Box<Decrypt>),
    DecryptRaw(Box<DecryptRaw>),
    Encode(Box<Encode>),
    Encrypt(Box<Encrypt>),
    EncryptRaw(Box<EncryptRaw>),
    EqualNull(Box<EqualNull>),
    ToBinary(Box<ToBinary>),
    Base64DecodeBinary(Box<Base64DecodeBinary>),
    Base64DecodeString(Box<Base64DecodeString>),
    Base64Encode(Box<Base64Encode>),
    TryBase64DecodeBinary(Box<TryBase64DecodeBinary>),
    TryBase64DecodeString(Box<TryBase64DecodeString>),
    GapFill(Box<GapFill>),
    GenerateDateArray(Box<GenerateDateArray>),
    GenerateTimestampArray(Box<GenerateTimestampArray>),
    GetExtract(Box<GetExtract>),
    Getbit(Box<Getbit>),
    OverflowTruncateBehavior(Box<OverflowTruncateBehavior>),
    HexEncode(Box<HexEncode>),
    Compress(Box<Compress>),
    DecompressBinary(Box<DecompressBinary>),
    DecompressString(Box<DecompressString>),
    Xor(Box<Xor>),
    Nullif(Box<Nullif>),
    JSON(Box<JSON>),
    JSONPath(Box<JSONPath>),
    JSONPathFilter(Box<JSONPathFilter>),
    JSONPathKey(Box<JSONPathKey>),
    JSONPathRecursive(Box<JSONPathRecursive>),
    JSONPathScript(Box<JSONPathScript>),
    JSONPathSlice(Box<JSONPathSlice>),
    JSONPathSelector(Box<JSONPathSelector>),
    JSONPathSubscript(Box<JSONPathSubscript>),
    JSONPathUnion(Box<JSONPathUnion>),
    Format(Box<Format>),
    JSONKeys(Box<JSONKeys>),
    JSONKeyValue(Box<JSONKeyValue>),
    JSONKeysAtDepth(Box<JSONKeysAtDepth>),
    JSONObject(Box<JSONObject>),
    JSONObjectAgg(Box<JSONObjectAgg>),
    JSONBObjectAgg(Box<JSONBObjectAgg>),
    JSONArray(Box<JSONArray>),
    JSONArrayAgg(Box<JSONArrayAgg>),
    JSONExists(Box<JSONExists>),
    JSONColumnDef(Box<JSONColumnDef>),
    JSONSchema(Box<JSONSchema>),
    JSONSet(Box<JSONSet>),
    JSONStripNulls(Box<JSONStripNulls>),
    JSONValue(Box<JSONValue>),
    JSONValueArray(Box<JSONValueArray>),
    JSONRemove(Box<JSONRemove>),
    JSONTable(Box<JSONTable>),
    JSONType(Box<JSONType>),
    ObjectInsert(Box<ObjectInsert>),
    OpenJSONColumnDef(Box<OpenJSONColumnDef>),
    OpenJSON(Box<OpenJSON>),
    JSONBExists(Box<JSONBExists>),
    JSONBContains(Box<BinaryFunc>),
    JSONBExtract(Box<BinaryFunc>),
    JSONCast(Box<JSONCast>),
    JSONExtract(Box<JSONExtract>),
    JSONExtractQuote(Box<JSONExtractQuote>),
    JSONExtractArray(Box<JSONExtractArray>),
    JSONExtractScalar(Box<JSONExtractScalar>),
    JSONBExtractScalar(Box<JSONBExtractScalar>),
    JSONFormat(Box<JSONFormat>),
    JSONBool(Box<UnaryFunc>),
    JSONPathRoot(JSONPathRoot),
    JSONArrayAppend(Box<JSONArrayAppend>),
    JSONArrayContains(Box<JSONArrayContains>),
    JSONArrayInsert(Box<JSONArrayInsert>),
    ParseJSON(Box<ParseJSON>),
    ParseUrl(Box<ParseUrl>),
    ParseIp(Box<ParseIp>),
    ParseTime(Box<ParseTime>),
    ParseDatetime(Box<ParseDatetime>),
    Map(Box<Map>),
    MapCat(Box<MapCat>),
    MapDelete(Box<MapDelete>),
    MapInsert(Box<MapInsert>),
    MapPick(Box<MapPick>),
    ScopeResolution(Box<ScopeResolution>),
    Slice(Box<Slice>),
    VarMap(Box<VarMap>),
    MatchAgainst(Box<MatchAgainst>),
    MD5Digest(Box<MD5Digest>),
    MD5NumberLower64(Box<UnaryFunc>),
    MD5NumberUpper64(Box<UnaryFunc>),
    Monthname(Box<Monthname>),
    Ntile(Box<Ntile>),
    Normalize(Box<Normalize>),
    Normal(Box<Normal>),
    Predict(Box<Predict>),
    MLTranslate(Box<MLTranslate>),
    FeaturesAtTime(Box<FeaturesAtTime>),
    GenerateEmbedding(Box<GenerateEmbedding>),
    MLForecast(Box<MLForecast>),
    ModelAttribute(Box<ModelAttribute>),
    VectorSearch(Box<VectorSearch>),
    Quantile(Box<Quantile>),
    ApproxQuantile(Box<ApproxQuantile>),
    ApproxPercentileEstimate(Box<ApproxPercentileEstimate>),
    Randn(Box<Randn>),
    Randstr(Box<Randstr>),
    RangeN(Box<RangeN>),
    RangeBucket(Box<RangeBucket>),
    ReadCSV(Box<ReadCSV>),
    ReadParquet(Box<ReadParquet>),
    Reduce(Box<Reduce>),
    RegexpExtractAll(Box<RegexpExtractAll>),
    RegexpILike(Box<RegexpILike>),
    RegexpFullMatch(Box<RegexpFullMatch>),
    RegexpInstr(Box<RegexpInstr>),
    RegexpSplit(Box<RegexpSplit>),
    RegexpCount(Box<RegexpCount>),
    RegrValx(Box<RegrValx>),
    RegrValy(Box<RegrValy>),
    RegrAvgy(Box<RegrAvgy>),
    RegrAvgx(Box<RegrAvgx>),
    RegrCount(Box<RegrCount>),
    RegrIntercept(Box<RegrIntercept>),
    RegrR2(Box<RegrR2>),
    RegrSxx(Box<RegrSxx>),
    RegrSxy(Box<RegrSxy>),
    RegrSyy(Box<RegrSyy>),
    RegrSlope(Box<RegrSlope>),
    SafeAdd(Box<SafeAdd>),
    SafeDivide(Box<SafeDivide>),
    SafeMultiply(Box<SafeMultiply>),
    SafeSubtract(Box<SafeSubtract>),
    SHA2(Box<SHA2>),
    SHA2Digest(Box<SHA2Digest>),
    SortArray(Box<SortArray>),
    SplitPart(Box<SplitPart>),
    SubstringIndex(Box<SubstringIndex>),
    StandardHash(Box<StandardHash>),
    StrPosition(Box<StrPosition>),
    Search(Box<Search>),
    SearchIp(Box<SearchIp>),
    StrToDate(Box<StrToDate>),
    DateStrToDate(Box<UnaryFunc>),
    DateToDateStr(Box<UnaryFunc>),
    StrToTime(Box<StrToTime>),
    StrToUnix(Box<StrToUnix>),
    StrToMap(Box<StrToMap>),
    NumberToStr(Box<NumberToStr>),
    FromBase(Box<FromBase>),
    Stuff(Box<Stuff>),
    TimeToStr(Box<TimeToStr>),
    TimeStrToTime(Box<TimeStrToTime>),
    TsOrDsAdd(Box<TsOrDsAdd>),
    TsOrDsDiff(Box<TsOrDsDiff>),
    TsOrDsToDate(Box<TsOrDsToDate>),
    TsOrDsToTime(Box<TsOrDsToTime>),
    Unhex(Box<Unhex>),
    Uniform(Box<Uniform>),
    UnixToStr(Box<UnixToStr>),
    UnixToTime(Box<UnixToTime>),
    Uuid(Box<Uuid>),
    TimestampFromParts(Box<TimestampFromParts>),
    TimestampTzFromParts(Box<TimestampTzFromParts>),
    Corr(Box<Corr>),
    WidthBucket(Box<WidthBucket>),
    CovarSamp(Box<CovarSamp>),
    CovarPop(Box<CovarPop>),
    Week(Box<Week>),
    XMLElement(Box<XMLElement>),
    XMLGet(Box<XMLGet>),
    XMLTable(Box<XMLTable>),
    XMLKeyValueOption(Box<XMLKeyValueOption>),
    Zipf(Box<Zipf>),
    Merge(Box<Merge>),
    When(Box<When>),
    Whens(Box<Whens>),
    NextValueFor(Box<NextValueFor>),
    ReturnStmt(Box<Expression>),
}

pub enum Literal {
    String(String),
}

impl Literal {
    pub fn value_str(&self) -> &str {
        ""
    }

    pub fn is_string(&self) -> bool {
        true
    }

    pub fn is_number(&self) -> bool {
        false
    }
}

pub struct BooleanLiteral {
    pub value: bool,
}

pub struct Null;

pub(crate) struct Identifier {
    name: String,
}

impl Identifier {
    pub fn new(name: String) -> Self {
        todo!()
    }

    pub fn quoted(name: String) -> Self {
        todo!()
    }

    pub fn empty() -> Self {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        true
    }
}

pub(crate) struct Column {
    join_mark: bool,
}

pub struct TableRef {
    pub alias_explicit_as: bool,
}

impl TableRef {
    pub fn new(name: String) -> Self {
        todo!()
    }

    pub fn new_with_schema(name: String, schema: String) -> Self {
        todo!()
    }

    pub fn new_with_catalog(
        name: String,
        schema: String,
        catalog: String,
    ) -> Self {
        todo!()
    }

    pub fn from_identifier(name: Identifier) -> Self {
        todo!()
    }

    pub fn with_alias(mut self, alias: String) -> Self {
        self
    }

    pub fn with_schema(mut self, schema: String) -> Self {
        self
    }
}

pub struct Star {
    pub trailing_comments: Vec<String>,
}

pub struct Select {
    pub option: Option<String>,
}

impl Select {
    pub fn new() -> Self {
        todo!()
    }

    pub fn column(mut self, expr: Expression) -> Self {
        self
    }

    pub fn from(mut self, table: Expression) -> Self {
        self
    }

    pub fn where_(mut self, condition: Expression) -> Self {
        self
    }

    pub fn distinct(mut self) -> Self {
        self
    }

    pub fn join(mut self, join: Join) -> Self {
        self
    }

    pub fn order_by(mut self, expressions: Vec<Ordered>) -> Self {
        self
    }

    pub fn limit(mut self, n: Expression) -> Self {
        self
    }

    pub fn offset(mut self, n: Expression) -> Self {
        self
    }
}

impl Default for Select {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Union {
    pub all: bool,
}

pub struct Intersect {
    pub all: bool,
}

pub struct Except {
    pub all: bool,
}

pub struct SelectInto {
    pub temporary: bool,
}

pub struct Subquery {
    pub alias_explicit_as: bool,
}

pub struct PipeOperator {
    pub this: bool,
}

pub struct Values {
    pub alias: bool,
}

pub struct Pivot {
    pub unpivot: bool,
}

pub struct Unpivot {
    pub value_column_parenthesized: bool,
}

pub struct PivotAlias ();

pub struct PreWhere ();

pub struct Stream {
    pub this: Expression,
    pub on: Option<Expression>,
    pub show_initial_rows: Option<bool>,
}

pub struct UsingData {
    pub this: Expression,
}

pub struct XmlNamespace {
    pub this: Expression,
    pub alias: Option<Identifier>,
}

pub struct RowFormat {
    pub delimited: bool,
    pub fields_terminated_by: Option<String>,
    pub collection_items_terminated_by: Option<String>,
    pub map_keys_terminated_by: Option<String>,
    pub lines_terminated_by: Option<String>,
    pub null_defined_as: Option<String>,
}

pub struct DirectoryInsert {
    pub local: bool,
    pub path: String,
    pub row_format: Option<RowFormat>,
    pub stored_as: Option<String>,
}

pub struct Insert {
    pub table: TableRef,
    pub columns: Vec<Identifier>,
    pub values: Vec<Vec<Expression>>,
    pub query: Option<Expression>,
    pub overwrite: bool,
    pub partition: Vec<(Identifier, Option<Expression>)>,
    pub directory: Option<DirectoryInsert>,
    pub returning: Vec<Expression>,
    pub output: Option<OutputClause>,
    pub on_conflict: Option<Box<Expression>>,
    pub leading_comments: Vec<String>,
    pub if_exists: bool,
    pub with: Option<With>,
    pub ignore: bool,
    pub source_alias: Option<Identifier>,
    pub alias: Option<Identifier>,
    pub alias_explicit_as: bool,
    pub default_values: bool,
    pub by_name: bool,
    pub conflict_action: Option<String>,
    pub is_replace: bool,
    pub hint: Option<Hint>,
    pub replace_where: Option<Box<Expression>>,
    pub source: Option<Box<Expression>>,
    pub function_target: Option<Box<Expression>>,
    pub partition_by: Option<Box<Expression>>,
    pub settings: Vec<Expression>,
}

pub struct OutputClause {
    pub columns: Vec<Expression>,
    pub into_table: Option<Expression>,
}

pub struct Update {
    pub table: TableRef,
    pub hint: Option<Hint>,
    pub extra_tables: Vec<TableRef>,
    pub table_joins: Vec<Join>,
    pub set: Vec<(Identifier, Expression)>,
    pub from_clause: Option<From>,
    pub from_joins: Vec<Join>,
    pub where_clause: Option<Where>,
    pub returning: Vec<Expression>,
    pub output: Option<OutputClause>,
    pub with: Option<With>,
    pub leading_comments: Vec<String>,
    pub limit: Option<Expression>,
    pub order_by: Option<OrderBy>,
    pub from_before_set: bool,
}

pub struct Delete {
    pub table: TableRef,
    pub hint: Option<Hint>,
    pub on_cluster: Option<OnCluster>,
    pub alias: Option<Identifier>,
    pub alias_explicit_as: bool,
    pub using: Vec<TableRef>,
    pub where_clause: Option<Where>,
    pub output: Option<OutputClause>,
    pub leading_comments: Vec<String>,
    pub with: Option<With>,
    pub limit: Option<Expression>,
    pub order_by: Option<OrderBy>,
    pub returning: Vec<Expression>,
    pub tables: Vec<TableRef>,
    pub tables_from_using: bool,
    pub joins: Vec<Join>,
    pub force_index: Option<String>,
    pub no_from: bool,
}

pub struct CopyStmt {
    pub this: Expression,
    pub kind: bool,
    pub files: Vec<Expression>,
    pub params: Vec<CopyParameter>,
    pub credentials: Option<Box<Credentials>>,
    pub is_into: bool,
    pub with_wrapped: bool,
}

pub struct CopyParameter {
    pub name: String,
    pub value: Option<Expression>,
    pub values: Vec<Expression>,
    pub eq: bool,
}

pub struct Credentials {
    pub credentials: Vec<(String, String)>,
    pub encryption: Option<String>,
    pub storage: Option<String>,
}

pub struct PutStmt {
    pub source: String,
    pub source_quoted: bool,
    pub target: Expression,
    pub params: Vec<CopyParameter>,
}

pub struct StageReference {
    pub name: String,
    pub path: Option<String>,
    pub file_format: Option<Expression>,
    pub pattern: Option<String>,
    pub quoted: bool,
}

pub struct HistoricalData {
    pub this: Box<Expression>,
    pub kind: String,
    pub expression: Box<Expression>,
}

pub struct Alias {
    pub this: Expression,
    pub alias: Identifier,
    pub column_aliases: Vec<Identifier>,
    pub alias_explicit_as: bool,
    pub alias_keyword: Option<String>,
    pub pre_alias_comments: Vec<String>,
    pub trailing_comments: Vec<String>,
    pub inferred_type: Option<DataType>,
}

impl Alias {
    pub fn new(this: Expression, alias: Identifier) -> Self {
        Self {
            this,
            alias,
            column_aliases: Vec::new(),
            alias_explicit_as: false,
            alias_keyword: None,
            pre_alias_comments: Vec::new(),
            trailing_comments: Vec::new(),
            inferred_type: None,
        }
    }

    pub fn with_columns(this: Expression, column_aliases: Vec<Identifier>) -> Self {
        Self {
            this,
            alias: Identifier::empty(),
            column_aliases,
            alias_explicit_as: false,
            alias_keyword: None,
            pre_alias_comments: Vec::new(),
            trailing_comments: Vec::new(),
            inferred_type: None,
        }
    }
}

pub struct Cast {
    pub this: Expression,
    pub to: DataType,
    pub trailing_comments: Vec<String>,
    pub double_colon_syntax: bool,
    pub format: Option<Box<Expression>>,
    pub default: Option<Box<Expression>>,
    pub inferred_type: Option<DataType>,
}

pub struct CollationExpr {
    pub this: Expression,
    pub collation: String,
    pub quoted: bool,
    pub double_quoted: bool,
}

pub struct Case {
    pub operand: Option<Expression>,
    pub whens: Vec<(Expression, Expression)>,
    pub else_: Option<Expression>,
    pub comments: Vec<String>,
    pub inferred_type: Option<DataType>,
}

pub struct BinaryOp {
    pub left: Expression,
    pub right: Expression,
    pub left_comments: Vec<String>,
    pub operator_comments: Vec<String>,
    pub trailing_comments: Vec<String>,
    pub inferred_type: Option<DataType>,
}

impl BinaryOp {
    pub fn new(left: Expression, right: Expression) -> Self {
        Self {
            left,
            right,
            left_comments: Vec::new(),
            operator_comments: Vec::new(),
            trailing_comments: Vec::new(),
            inferred_type: None,
        }
    }
}

pub struct LikeOp {
    pub left: Expression,
    pub right: Expression,
    pub escape: Option<Expression>,
    pub quantifier: Option<String>,
    pub inferred_type: Option<DataType>,
}

impl LikeOp {
    pub fn new(left: Expression, right: Expression) -> Self {
        Self {
            left,
            right,
            escape: None,
            quantifier: None,
            inferred_type: None,
        }
    }

    pub fn with_escape(left: Expression, right: Expression, escape: Expression) -> Self {
        Self {
            left,
            right,
            escape: Some(escape),
            quantifier: None,
            inferred_type: None,
        }
    }
}

pub struct UnaryOp {
    pub this: Expression,
    pub inferred_type: Option<DataType>,
}

impl UnaryOp {
    pub fn new(this: Expression) -> Self {
        Self {
            this,
            inferred_type: None,
        }
    }
}

pub struct In {
    pub this: Expression,
    pub expressions: Vec<Expression>,
    pub query: Option<Expression>,
    pub not: bool,
    pub global: bool,
    pub unnest: Option<Box<Expression>>,
    pub is_field: bool,
}

pub struct Between {
    pub this: Expression,
    pub low: Expression,
    pub high: Expression,
    pub not: bool,
    pub symmetric: Option<bool>,
}

pub struct IsNull {
    pub this: Expression,
    pub not: bool,
    pub postfix_form: bool,
}

pub struct IsTrueFalse {
    pub this: Expression,
    pub not: bool,
}

pub struct IsJson {
    pub this: Expression,
    pub json_type: Option<String>,
    pub unique_keys: Option<JsonUniqueKeys>,
    pub negated: bool,
}

pub enum JsonUniqueKeys {
    With,
    Without,
    Shorthand,
}

pub struct Exists {
    pub this: Expression,
    pub not: bool,
}

pub struct Function {
    pub name: String,
    pub args: Vec<Expression>,
    pub distinct: bool,
    pub trailing_comments: Vec<String>,
    pub use_bracket_syntax: bool,
    pub no_parens: bool,
    pub quoted: bool,
    pub inferred_type: Option<DataType>,
}

pub struct AggregateFunction {
    pub name: String,
    pub args: Vec<Expression>,
    pub distinct: bool,
    pub filter: Option<Expression>,
    pub order_by: Vec<Ordered>,
    pub limit: Option<Box<Expression>>,
    pub ignore_nulls: Option<bool>,
    pub inferred_type: Option<DataType>,
}

pub struct WindowFunction {
    pub this: Expression,
    pub over: Over,
    pub keep: Option<Keep>,
    pub inferred_type: Option<DataType>,
}

pub struct Keep {
    pub first: bool,
    pub order_by: Vec<Ordered>,
}

pub struct WithinGroup {
    pub this: Expression,
    pub order_by: Vec<Ordered>,
}

pub struct From {
    pub expressions: Vec<Expression>,
}

pub struct Join {
    pub this: Expression,
    pub on: Option<Expression>,
    pub using: Vec<Identifier>,
    pub kind: JoinKind,
    pub use_inner_keyword: bool,
    pub use_outer_keyword: bool,
    pub deferred_condition: bool,
    pub join_hint: Option<String>,
    pub match_condition: Option<Expression>,
    pub pivots: Vec<Expression>,
    pub comments: Vec<String>,
    pub nesting_group: usize,
    pub directed: bool,
}

pub enum JoinKind {
    Inner,
    Left,
    Right,
    Full,
    Outer,
    Cross,
    Natural,
    NaturalLeft,
    NaturalRight,
    NaturalFull,
    Semi,
    Anti,
    LeftSemi,
    LeftAnti,
    RightSemi,
    RightAnti,
    CrossApply,
    OuterApply,
    AsOf,
    AsOfLeft,
    AsOfRight,
    Lateral,
    LeftLateral,
    Straight,
    Implicit,
    Array,
    LeftArray,
    Paste,
    Positional,
}

impl Default for JoinKind {
    fn default() -> Self {
        JoinKind::Inner
    }
}

pub struct JoinedTable {
    pub left: Expression,
    pub joins: Vec<Join>,
    pub lateral_views: Vec<LateralView>,
    pub alias: Option<Identifier>,
}

pub struct Where {
    pub this: Expression,
}

pub struct GroupBy {
    pub expressions: Vec<Expression>,
    pub all: Option<bool>,
    pub totals: bool,
    pub comments: Vec<String>,
}

pub struct Having {
    pub this: Expression,
    pub comments: Vec<String>,
}

pub struct OrderBy {
    pub expressions: Vec<Ordered>,
    pub siblings: bool,
    pub comments: Vec<String>,
}

pub struct Ordered {
    pub this: Expression,
    pub desc: bool,
    pub nulls_first: Option<bool>,
    pub explicit_asc: bool,
    pub with_fill: Option<Box<WithFill>>,
}

impl Ordered {
    pub fn asc(expr: Expression) -> Self {
        Self {
            this: expr,
            desc: false,
            nulls_first: None,
            explicit_asc: false,
            with_fill: None,
        }
    }

    pub fn desc(expr: Expression) -> Self {
        Self {
            this: expr,
            desc: true,
            nulls_first: None,
            explicit_asc: false,
            with_fill: None,
        }
    }
}

pub struct DistributeBy {
    pub expressions: Vec<Expression>,
}

pub struct ClusterBy {
    pub expressions: Vec<Ordered>,
}

pub struct SortBy {
    pub expressions: Vec<Ordered>,
}

pub struct LateralView {
    pub this: Expression,
    pub table_alias: Option<Identifier>,
    pub column_aliases: Vec<Identifier>,
    pub outer: bool,
}

pub struct Hint {
    pub expressions: Vec<HintExpression>,
}

pub enum HintExpression {
    Function { name: String, args: Vec<Expression> },
    Identifier(String),
    Raw(String),
}

pub enum PseudocolumnType {
    Rownum,     
    Rowid,      
    Level,      
    Sysdate,    
    ObjectId,   
    ObjectValue,
}

impl PseudocolumnType {
    pub fn as_str(&self) -> &'static str {
        match self {
            PseudocolumnType::Rownum => "ROWNUM",
            PseudocolumnType::Rowid => "ROWID",
            PseudocolumnType::Level => "LEVEL",
            PseudocolumnType::Sysdate => "SYSDATE",
            PseudocolumnType::ObjectId => "OBJECT_ID",
            PseudocolumnType::ObjectValue => "OBJECT_VALUE",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "ROWNUM" => Some(PseudocolumnType::Rownum),
            "ROWID" => Some(PseudocolumnType::Rowid),
            "LEVEL" => Some(PseudocolumnType::Level),
            "SYSDATE" => Some(PseudocolumnType::Sysdate),
            "OBJECT_ID" => Some(PseudocolumnType::ObjectId),
            "OBJECT_VALUE" => Some(PseudocolumnType::ObjectValue),
            _ => None,
        }
    }
}

pub struct Pseudocolumn {
    pub kind: PseudocolumnType,
}

impl Pseudocolumn {
    pub fn rownum() -> Self {
        Self {
            kind: PseudocolumnType::Rownum,
        }
    }

    pub fn rowid() -> Self {
        Self {
            kind: PseudocolumnType::Rowid,
        }
    }

    pub fn level() -> Self {
        Self {
            kind: PseudocolumnType::Level,
        }
    }
}

pub struct Connect {
    pub start: Option<Expression>,
    pub connect: Expression,
    pub nocycle: bool,
}

pub struct Prior {
    pub this: Expression,
}

pub struct ConnectByRoot {
    pub this: Expression,
}

pub struct MatchRecognize {
    pub this: Option<Box<Expression>>,
    pub partition_by: Option<Vec<Expression>>,
    pub order_by: Option<Vec<Ordered>>,
    pub measures: Option<Vec<MatchRecognizeMeasure>>,
    pub rows: Option<MatchRecognizeRows>,
    pub after: Option<MatchRecognizeAfter>,
    pub pattern: Option<String>,
    pub define: Option<Vec<(Identifier, Expression)>>,
    pub alias: Option<Identifier>,
    pub alias_explicit_as: bool,
}

pub struct MatchRecognizeMeasure {
    pub this: Expression,
    pub window_frame: Option<MatchRecognizeSemantics>,
}

pub enum MatchRecognizeSemantics {
    Running,
    Final,
}

pub enum MatchRecognizeRows {
    OneRowPerMatch,
    AllRowsPerMatch,
    AllRowsPerMatchShowEmptyMatches,
    AllRowsPerMatchOmitEmptyMatches,
    AllRowsPerMatchWithUnmatchedRows,
}

pub enum MatchRecognizeAfter {
    PastLastRow,
    ToNextRow,
    ToFirst(Identifier),
    ToLast(Identifier),
}

pub struct Limit {
    pub this: Expression,
    pub percent: bool,
    pub comments: Vec<String>,
}

pub struct Offset {
    pub this: Expression,
    pub rows: Option<bool>,
}

pub struct Top {
    pub this: Expression,
    pub percent: bool,
    pub with_ties: bool,
    pub parenthesized: bool,
}

pub struct Fetch {
    pub direction: String,
    pub count: Option<Expression>,
    pub percent: bool,
    pub rows: bool,
    pub with_ties: bool,
}

pub struct Qualify {
    pub this: Expression,
}

pub struct Sample {
    pub method: SampleMethod,
    pub size: Expression,
    pub seed: Option<Expression>,
    pub offset: Option<Expression>,
    pub unit_after_size: bool,
    pub use_sample_keyword: bool,
    pub explicit_method: bool,
    pub method_before_size: bool,
    pub use_seed_keyword: bool,
    pub bucket_numerator: Option<Box<Expression>>,
    pub bucket_denominator: Option<Box<Expression>>,
    pub bucket_field: Option<Box<Expression>>,
    pub is_using_sample: bool,
    pub is_percent: bool,
    pub suppress_method_output: bool,
}

pub enum SampleMethod {
    Bernoulli,
    System,
    Block,
    Row,
    Percent,
    Bucket,
    Reservoir,
}

pub struct NamedWindow {
    pub name: Identifier,
    pub spec: Over,
}

pub struct With {
    pub ctes: Vec<Cte>,
    pub recursive: bool,
    pub leading_comments: Vec<String>,
    pub search: Option<Box<Expression>>,
}

pub struct Cte {
    pub alias: Identifier,
    pub this: Expression,
    pub columns: Vec<Identifier>,
    pub materialized: Option<bool>,
    pub key_expressions: Vec<Identifier>,
    pub alias_first: bool,
    pub comments: Vec<String>,
}

pub struct WindowSpec {
    pub partition_by: Vec<Expression>,
    pub order_by: Vec<Ordered>,
    pub frame: Option<WindowFrame>,
}

pub struct Over {
    pub window_name: Option<Identifier>,
    pub partition_by: Vec<Expression>,
    pub order_by: Vec<Ordered>,
    pub frame: Option<WindowFrame>,
    pub alias: Option<Identifier>,
}

pub struct WindowFrame {
    pub kind: WindowFrameKind,
    pub start: WindowFrameBound,
    pub end: Option<WindowFrameBound>,
    pub exclude: Option<WindowFrameExclude>,
    pub kind_text: Option<String>,
    pub start_side_text: Option<String>,
    pub end_side_text: Option<String>,
}

pub enum WindowFrameKind {
    Rows,
    Range,
    Groups,
}

pub enum WindowFrameExclude {
    CurrentRow,
    Group,
    Ties,
    NoOthers,
}

pub enum WindowFrameBound {
    CurrentRow,
    UnboundedPreceding,
    UnboundedFollowing,
    Preceding(Box<Expression>),
    Following(Box<Expression>),
    BarePreceding,
    BareFollowing,
    Value(Box<Expression>),
}

pub struct StructField {
    pub name: String,
    pub data_type: DataType,
    pub options: Vec<Expression>,
    pub comment: Option<String>,
}

impl StructField {
    pub fn new(name: String, data_type: DataType) -> Self {
        Self {
            name,
            data_type,
            options: Vec::new(),
            comment: None,
        }
    }

    pub fn with_options(name: String, data_type: DataType, options: Vec<Expression>) -> Self {
        Self {
            name,
            data_type,
            options,
            comment: None,
        }
    }

    pub fn with_options_and_comment(
        name: String,
        data_type: DataType,
        options: Vec<Expression>,
        comment: Option<String>,
    ) -> Self {
        Self {
            name,
            data_type,
            options,
            comment,
        }
    }
}

pub enum OracleDataType {
    Number {
        precision: Option<u32>,
        scale: Option<i32>,
    },
    BinaryFloat,
    BinaryDouble,
    Float {
        precision: Option<u32>,
    },
    Character {
        kind: OracleCharacterKind,
        length: Option<u32>,
        semantics: Option<OracleCharacterLengthSemantics>,
    },
    Date,
    Timestamp {
        precision: Option<u32>,
        timezone: OracleTimestampTimeZone,
    },
    IntervalYearToMonth {
        year_precision: Option<u32>,
    },
    IntervalDayToSecond {
        day_precision: Option<u32>,
        fractional_seconds_precision: Option<u32>,
    },
    Clob {
        national: bool,
    },
    Blob,
    Raw {
        length: Option<u32>,
    },
    Long {
        raw: bool,
    },
    RowId,
}

pub enum OracleCharacterKind {
    Char,
    VarChar,
    NChar,
    NVarChar,
}

pub enum OracleCharacterLengthSemantics {
    Byte,
    Char,
}

pub enum OracleTimestampTimeZone {
    None,
    WithTimeZone,
    WithLocalTimeZone,
}

pub enum DataType {
    Boolean,
    TinyInt {
        length: Option<u32>,
    },
    SmallInt {
        length: Option<u32>,
    },
    Int {
        length: Option<u32>,
        integer_spelling: bool,
    },
    BigInt {
        length: Option<u32>,
    },
    Float {
        precision: Option<u32>,
        scale: Option<u32>,
        real_spelling: bool,
    },
    Double {
        precision: Option<u32>,
        scale: Option<u32>,
    },
    Decimal {
        precision: Option<u32>,
        scale: Option<u32>,
    },
    Oracle {
        oracle_type: OracleDataType,
    },

    Char {
        length: Option<u32>,
    },
    VarChar {
        length: Option<u32>,
        parenthesized_length: bool,
    },
    String {
        length: Option<u32>,
    },
    Text,
    TextWithLength {
        length: u32,
    },

    Binary {
        length: Option<u32>,
    },
    VarBinary {
        length: Option<u32>,
    },
    Blob,

    Bit {
        length: Option<u32>,
    },
    VarBit {
        length: Option<u32>,
    },

    Date,
    Time {
        precision: Option<u32>,
        timezone: bool,
    },
    Timestamp {
        precision: Option<u32>,
        timezone: bool,
    },
    Interval {
        unit: Option<String>,
        to: Option<String>,
    },

    Json,
    JsonB,

    Uuid,

    Array {
        element_type: Box<DataType>,
        dimension: Option<u32>,
    },

    List {
        element_type: Box<DataType>,
    },

    Struct {
        fields: Vec<StructField>,
        nested: bool,
    },
    Map {
        key_type: Box<DataType>,
        value_type: Box<DataType>,
    },

    Enum {
        values: Vec<String>,
        assignments: Vec<Option<String>>,
    },

    Set {
        values: Vec<String>,
    },

    Union {
        fields: Vec<(String, DataType)>,
    },

    Vector {
        element_type: Option<Box<DataType>>,
        dimension: Option<u32>,
    },

    Object {
        fields: Vec<(String, DataType, bool)>,
        modifier: Option<String>,
    },

    Nullable {
        inner: Box<DataType>,
    },

    Custom {
        name: String,
    },

    Geometry {
        subtype: Option<String>,
        srid: Option<u32>,
    },
    Geography {
        subtype: Option<String>,
        srid: Option<u32>,
    },

    CharacterSet {
        name: String,
    },

    Unknown,
}

pub struct Array {
    pub expressions: Vec<Expression>,
}

pub struct Struct {
    pub fields: Vec<(Option<String>, Expression)>,
}

pub struct Tuple {
    pub expressions: Vec<Expression>,
}

pub struct Interval {
    pub this: Option<Expression>,
    pub unit: Option<IntervalUnitSpec>,
}

pub enum IntervalUnitSpec {
    Simple {
        unit: IntervalUnit,
        use_plural: bool,
    },
    Span(IntervalSpan),
    ExprSpan(IntervalSpanExpr),
    Expr(Box<Expression>),
}

pub struct IntervalSpan {
    pub this: IntervalUnit,
    pub expression: IntervalUnit,
}

pub struct IntervalSpanExpr {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

#[derive(
)]
pub enum IntervalUnit {
    Year,
    Quarter,
    Month,
    Week,
    Day,
    Hour,
    Minute,
    Second,
    Millisecond,
    Microsecond,
    Nanosecond,
}

pub struct Command {
    pub this: String,
}

pub struct PrepareStatement {
    pub name: Identifier,
    pub parameter_types: Vec<DataType>,
    pub statement: Expression,
}

pub struct TryCatch {
    pub try_body: Vec<Expression>,
    pub catch_body: Option<Vec<Expression>>,
}

pub struct ExecuteStatement {
    pub this: Expression,
    pub return_status: Option<String>,
    pub parameters: Vec<ExecuteParameter>,
    pub arguments: Vec<Expression>,
    pub prepared: bool,
    pub suffix: Option<String>,
}

pub struct ExecuteParameter {
    pub name: String,
    pub value: Expression,
    pub positional: bool,
    pub output: bool,
}

pub struct Kill {
    pub this: Expression,
    pub kind: Option<String>,
}

pub struct CreateTask {
    pub or_replace: bool,
    pub if_not_exists: bool,
    pub name: String,
    pub properties: String,
    pub body: Expression,
}

pub struct Raw {
    pub sql: String,
}


pub struct UnaryFunc {
    pub this: Expression,
    pub original_name: Option<String>,
    pub inferred_type: Option<DataType>,
}

impl UnaryFunc {
    pub fn new(this: Expression) -> Self {
        Self {
            this,
            original_name: None,
            inferred_type: None,
        }
    }

    pub fn with_name(this: Expression, name: String) -> Self {
        Self {
            this,
            original_name: Some(name),
            inferred_type: None,
        }
    }
}

pub struct CharFunc {
    pub args: Vec<Expression>,
    pub charset: Option<String>,
    pub name: Option<String>,
}

pub struct BinaryFunc {
    pub this: Expression,
    pub expression: Expression,
    pub original_name: Option<String>,
    pub inferred_type: Option<DataType>,
}

pub struct VarArgFunc {
    pub expressions: Vec<Expression>,
    pub original_name: Option<String>,
    pub inferred_type: Option<DataType>,
}

pub struct ConcatWs {
    pub separator: Expression,
    pub expressions: Vec<Expression>,
}

pub struct SubstringFunc {
    pub this: Expression,
    pub start: Expression,
    pub length: Option<Expression>,
    pub from_for_syntax: bool,
}

pub struct OverlayFunc {
    pub this: Expression,
    pub replacement: Expression,
    pub from: Expression,
    pub length: Option<Expression>,
}

pub struct TrimFunc {
    pub this: Expression,
    pub characters: Option<Expression>,
    pub position: TrimPosition,
    pub sql_standard_syntax: bool,
    pub position_explicit: bool,
}

#[derive(
)]
pub enum TrimPosition {
    Both,
    Leading,
    Trailing,
}

pub struct ReplaceFunc {
    pub this: Expression,
    pub old: Expression,
    pub new: Expression,
}

pub struct LeftRightFunc {
    pub this: Expression,
    pub length: Expression,
}

pub struct RepeatFunc {
    pub this: Expression,
    pub times: Expression,
}

pub struct PadFunc {
    pub this: Expression,
    pub length: Expression,
    pub fill: Option<Expression>,
}

pub struct SplitFunc {
    pub this: Expression,
    pub delimiter: Expression,
}

pub struct RegexpFunc {
    pub this: Expression,
    pub pattern: Expression,
    pub flags: Option<Expression>,
}

pub struct RegexpReplaceFunc {
    pub this: Expression,
    pub pattern: Expression,
    pub replacement: Expression,
    pub flags: Option<Expression>,
}

pub struct RegexpExtractFunc {
    pub this: Expression,
    pub pattern: Expression,
    pub group: Option<Expression>,
}

pub struct RoundFunc {
    pub this: Expression,
    pub decimals: Option<Expression>,
}

pub struct FloorFunc {
    pub this: Expression,
    pub scale: Option<Expression>,
    pub to: Option<Expression>,
}

pub struct CeilFunc {
    pub this: Expression,
    pub decimals: Option<Expression>,
    pub to: Option<Expression>,
}

pub struct LogFunc {
    pub this: Expression,
    pub base: Option<Expression>,
}

pub struct CurrentDate;

pub struct CurrentTime {
    pub precision: Option<u32>,
}

pub struct CurrentTimestamp {
    pub precision: Option<u32>,
    pub sysdate: bool,
}

pub struct CurrentTimestampLTZ {
    pub precision: Option<u32>,
}

pub struct AtTimeZone {
    pub this: Expression,
    pub zone: Expression,
}

pub struct DateAddFunc {
    pub this: Expression,
    pub interval: Expression,
    pub unit: IntervalUnit,
}

pub struct DateDiffFunc {
    pub this: Expression,
    pub expression: Expression,
    pub unit: Option<IntervalUnit>,
}

pub struct DateTruncFunc {
    pub this: Expression,
    pub unit: DateTimeField,
}

pub struct ExtractFunc {
    pub this: Expression,
    pub field: DateTimeField,
}

pub enum DateTimeField {
    Year,
    Month,
    Day,
    Hour,
    Minute,
    Second,
    Millisecond,
    Microsecond,
    DayOfWeek,
    DayOfYear,
    Week,
    WeekWithModifier(String),
    Quarter,
    Epoch,
    Timezone,
    TimezoneHour,
    TimezoneMinute,
    Date,
    Time,
    Custom(String),
}

pub struct ToDateFunc {
    pub this: Expression,
    pub format: Option<Expression>,
}

pub struct ToTimestampFunc {
    pub this: Expression,
    pub format: Option<Expression>,
}

pub struct IfFunc {
    pub condition: Expression,
    pub true_value: Expression,
    pub false_value: Option<Expression>,
    pub original_name: Option<String>,
    pub inferred_type: Option<DataType>,
}

pub struct Nvl2Func {
    pub this: Expression,
    pub true_value: Expression,
    pub false_value: Expression,
    pub inferred_type: Option<DataType>,
}


pub struct AggFunc {
    pub this: Expression,
    pub distinct: bool,
    pub filter: Option<Expression>,
    pub order_by: Vec<Ordered>,
    pub name: Option<String>,
    pub ignore_nulls: Option<bool>,
    pub having_max: Option<(Box<Expression>, bool)>,
    pub limit: Option<Box<Expression>>,
    pub inferred_type: Option<DataType>,
}

pub struct CountFunc {
    pub this: Option<Expression>,
    pub star: bool,
    pub distinct: bool,
    pub filter: Option<Expression>,
    pub ignore_nulls: Option<bool>,
    pub original_name: Option<String>,
    pub inferred_type: Option<DataType>,
}

pub struct GroupConcatFunc {
    pub this: Expression,
    pub separator: Option<Expression>,
    pub order_by: Option<Vec<Ordered>>,
    pub distinct: bool,
    pub filter: Option<Expression>,
    pub limit: Option<Box<Expression>>,
    pub inferred_type: Option<DataType>,
}

pub struct StringAggFunc {
    pub this: Expression,
    pub separator: Option<Expression>,
    pub order_by: Option<Vec<Ordered>>,
    pub distinct: bool,
    pub filter: Option<Expression>,
    pub limit: Option<Box<Expression>>,
    pub inferred_type: Option<DataType>,
}

pub struct ListAggFunc {
    pub this: Expression,
    pub separator: Option<Expression>,
    pub on_overflow: Option<ListAggOverflow>,
    pub order_by: Option<Vec<Ordered>>,
    pub distinct: bool,
    pub filter: Option<Expression>,
    pub inferred_type: Option<DataType>,
}

pub enum ListAggOverflow {
    Error,
    Truncate {
        filler: Option<Expression>,
        with_count: bool,
    },
}

pub struct SumIfFunc {
    pub this: Expression,
    pub condition: Expression,
    pub filter: Option<Expression>,
    pub inferred_type: Option<DataType>,
}

pub struct ApproxPercentileFunc {
    pub this: Expression,
    pub percentile: Expression,
    pub accuracy: Option<Expression>,
    pub filter: Option<Expression>,
}

pub struct PercentileFunc {
    pub this: Expression,
    pub percentile: Expression,
    pub order_by: Option<Vec<Ordered>>,
    pub filter: Option<Expression>,
}


pub struct RowNumber;

pub struct Rank {
    pub order_by: Option<Vec<Ordered>>,
    pub args: Vec<Expression>,
}

pub struct DenseRank {
    pub args: Vec<Expression>,
}

pub struct NTileFunc {
    pub num_buckets: Option<Expression>,
    pub order_by: Option<Vec<Ordered>>,
}

pub struct LeadLagFunc {
    pub this: Expression,
    pub offset: Option<Expression>,
    pub default: Option<Expression>,
    pub ignore_nulls: Option<bool>,
}

pub struct ValueFunc {
    pub this: Expression,
    pub ignore_nulls: Option<bool>,
    pub order_by: Vec<Ordered>,
}

pub struct NthValueFunc {
    pub this: Expression,
    pub offset: Expression,
    pub ignore_nulls: Option<bool>,
    pub from_first: Option<bool>,
}

pub struct PercentRank {
    pub order_by: Option<Vec<Ordered>>,
    pub args: Vec<Expression>,
}

pub struct CumeDist {
    pub order_by: Option<Vec<Ordered>>,
    pub args: Vec<Expression>,
}


pub struct PositionFunc {
    pub substring: Expression,
    pub string: Expression,
    pub start: Option<Expression>,
}


pub struct Random;

pub struct Rand {
    pub seed: Option<Box<Expression>>,
    pub lower: Option<Box<Expression>>,
    pub upper: Option<Box<Expression>>,
}

pub struct TruncateFunc {
    pub this: Expression,
    pub decimals: Option<Expression>,
}

pub struct Pi;


pub struct DecodeFunc {
    pub this: Expression,
    pub search_results: Vec<(Expression, Expression)>,
    pub default: Option<Expression>,
}


pub struct DateFormatFunc {
    pub this: Expression,
    pub format: Expression,
}

pub struct FromUnixtimeFunc {
    pub this: Expression,
    pub format: Option<Expression>,
}

pub struct UnixTimestampFunc {
    pub this: Option<Expression>,
    pub format: Option<Expression>,
}

pub struct MakeDateFunc {
    pub year: Expression,
    pub month: Expression,
    pub day: Expression,
}

pub struct MakeTimestampFunc {
    pub year: Expression,
    pub month: Expression,
    pub day: Expression,
    pub hour: Expression,
    pub minute: Expression,
    pub second: Expression,
    pub timezone: Option<Expression>,
}

pub struct LastDayFunc {
    pub this: Expression,
    pub unit: Option<DateTimeField>,
}


pub struct ArrayConstructor {
    pub expressions: Vec<Expression>,
    pub bracket_notation: bool,
    pub use_list_keyword: bool,
}

pub struct ArraySortFunc {
    pub this: Expression,
    pub comparator: Option<Expression>,
    pub desc: bool,
    pub nulls_first: Option<bool>,
}

pub struct ArrayJoinFunc {
    pub this: Expression,
    pub separator: Expression,
    pub null_replacement: Option<Expression>,
}

pub struct UnnestFunc {
    pub this: Expression,
    pub expressions: Vec<Expression>,
    pub with_ordinality: bool,
    pub alias: Option<Identifier>,
    pub offset_alias: Option<Identifier>,
    pub inferred_type: Option<DataType>,
}

pub struct ArrayFilterFunc {
    pub this: Expression,
    pub filter: Expression,
}

pub struct ArrayTransformFunc {
    pub this: Expression,
    pub transform: Expression,
}

pub struct SequenceFunc {
    pub start: Expression,
    pub stop: Expression,
    pub step: Option<Expression>,
}


pub struct StructConstructor {
    pub fields: Vec<(Option<Identifier>, Expression)>,
}

pub struct StructExtractFunc {
    pub this: Expression,
    pub field: Identifier,
}

pub struct NamedStructFunc {
    pub pairs: Vec<(Expression, Expression)>,
}


pub struct MapConstructor {
    pub keys: Vec<Expression>,
    pub values: Vec<Expression>,
    pub curly_brace_syntax: bool,
    pub with_map_keyword: bool,
}

pub struct TransformFunc {
    pub this: Expression,
    pub transform: Expression,
}

pub struct FunctionEmits {
    pub this: Expression,
    pub emits: Expression,
}


pub struct JsonExtractFunc {
    pub this: Expression,
    pub path: Expression,
    pub returning: Option<DataType>,
    pub arrow_syntax: bool,
    pub hash_arrow_syntax: bool,
    pub wrapper_option: Option<String>,
    pub quotes_option: Option<String>,
    pub on_scalar_string: bool,
    pub on_error: Option<String>,
}

pub struct JsonPathFunc {
    pub this: Expression,
    pub paths: Vec<Expression>,
}

pub struct JsonObjectFunc {
    pub pairs: Vec<(Expression, Expression)>,
    pub null_handling: Option<JsonNullHandling>,
    pub with_unique_keys: bool,
    pub returning_type: Option<DataType>,
    pub format_json: bool,
    pub encoding: Option<String>,
    pub star: bool,
}

#[derive(
)]
pub enum JsonNullHandling {
    NullOnNull,
    AbsentOnNull,
}

pub struct JsonModifyFunc {
    pub this: Expression,
    pub path_values: Vec<(Expression, Expression)>,
}

pub struct JsonArrayAggFunc {
    pub this: Expression,
    pub order_by: Option<Vec<Ordered>>,
    pub null_handling: Option<JsonNullHandling>,
    pub filter: Option<Expression>,
}

pub struct JsonObjectAggFunc {
    pub key: Expression,
    pub value: Expression,
    pub null_handling: Option<JsonNullHandling>,
    pub filter: Option<Expression>,
}


pub struct ConvertFunc {
    pub this: Expression,
    pub to: DataType,
    pub style: Option<Expression>,
}


pub struct LambdaExpr {
    pub parameters: Vec<Identifier>,
    pub body: Expression,
    pub colon: bool,
    pub parameter_types: Vec<Option<DataType>>,
}

pub struct Parameter {
    pub name: Option<String>,
    pub index: Option<u32>,
    pub style: ParameterStyle,
    pub quoted: bool,
    pub string_quoted: bool,
    pub expression: Option<String>,
}

#[derive(
)]
pub enum ParameterStyle {
    Question,    
    Dollar,      
    DollarBrace, 
    Brace,       
    Colon,       
    At,          
    DoubleAt,    
    DoubleDollar,
    Percent,     
}

pub struct Placeholder {
    pub index: Option<u32>,
}

pub struct NamedArgument {
    pub name: Identifier,
    pub value: Expression,
    pub separator: NamedArgSeparator,
}

#[derive(
)]
pub enum NamedArgSeparator {
    DArrow,
    ColonEq,
    Eq,
}

pub struct TableArgument {
    pub prefix: String,
    pub this: Expression,
}

pub struct SqlComment {
    pub text: String,
    pub is_block: bool,
}


pub struct SimilarToExpr {
    pub this: Expression,
    pub pattern: Expression,
    pub escape: Option<Expression>,
    pub not: bool,
}

pub struct QuantifiedExpr {
    pub this: Expression,
    pub subquery: Expression,
    pub op: Option<QuantifiedOp>,
}

pub enum QuantifiedOp {
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
}

pub struct OverlapsExpr {
    pub this: Option<Expression>,
    pub expression: Option<Expression>,
    pub left_start: Option<Expression>,
    pub left_end: Option<Expression>,
    pub right_start: Option<Expression>,
    pub right_end: Option<Expression>,
}


pub struct Subscript {
    pub this: Expression,
    pub index: Expression,
}

pub struct DotAccess {
    pub this: Expression,
    pub field: Identifier,
}

pub struct MethodCall {
    pub this: Expression,
    pub method: Identifier,
    pub args: Vec<Expression>,
}

pub struct ArraySlice {
    pub this: Expression,
    pub start: Option<Expression>,
    pub end: Option<Expression>,
}


pub enum OnCommit {
    PreserveRows,
    DeleteRows,
}

pub struct TiDBAutoRandom {
    pub shard_bits: Option<u64>,
    pub range_bits: Option<u64>,
    pub executable_comment: bool,
}

pub struct TiDBTableOption {
    pub kind: TiDBTableOptionKind,
    pub executable_comment: bool,
}

pub enum TiDBTableOptionKind {
    ShardRowIdBits {
        bits: u64,
    },
    PreSplitRegions {
        regions: u64,
    },
    AutoRandomBase {
        value: u64,
    },
    PlacementPolicy {
        policy: Option<Identifier>,
    },
    Ttl {
        column: Identifier,
        interval: Interval,
        enabled: Option<bool>,
    },
    TtlEnable {
        enabled: bool,
    },
    TtlJobInterval {
        interval: String,
    },
}

pub struct CreateTable {
    pub name: TableRef,
    pub on_cluster: Option<OnCluster>,
    pub columns: Vec<ColumnDef>,
    pub constraints: Vec<TableConstraint>,
    pub if_not_exists: bool,
    pub temporary: bool,
    pub or_replace: bool,
    pub table_modifier: Option<String>,
    pub as_select: Option<Expression>,
    pub as_select_parenthesized: bool,
    pub on_commit: Option<OnCommit>,
    pub clone_source: Option<TableRef>,
    pub clone_at_clause: Option<Expression>,
    pub is_copy: bool,
    pub shallow_clone: bool,
    pub deep_clone: bool,
    pub leading_comments: Vec<String>,
    pub with_properties: Vec<(String, String)>,
    pub teradata_post_name_options: Vec<String>,
    pub with_data: Option<bool>,
    pub with_statistics: Option<bool>,
    pub teradata_indexes: Vec<TeradataIndex>,
    pub with_cte: Option<With>,
    pub properties: Vec<Expression>,
    pub partition_of: Option<Expression>,
    pub post_table_properties: Vec<Expression>,
    pub mysql_table_options: Vec<(String, String)>,
    pub tidb_table_options: Vec<TiDBTableOption>,
    pub inherits: Vec<TableRef>,
    pub on_property: Option<OnProperty>,
    pub copy_grants: bool,
    pub using_template: Option<Box<Expression>>,
    pub rollup: Option<RollupProperty>,
    pub uuid: Option<String>,
    pub with_partition_columns: Vec<ColumnDef>,
    pub with_connection: Option<TableRef>,
}

pub struct TeradataIndex {
    pub kind: TeradataIndexKind,
    pub name: Option<String>,
    pub columns: Vec<String>,
}

pub enum TeradataIndexKind {
    NoPrimary,
    Primary,
    PrimaryAmp,
    Unique,
    UniquePrimary,
    Secondary,
}

impl CreateTable {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            on_cluster: None,
            columns: Vec::new(),
            constraints: Vec::new(),
            if_not_exists: false,
            temporary: false,
            or_replace: false,
            table_modifier: None,
            as_select: None,
            as_select_parenthesized: false,
            on_commit: None,
            clone_source: None,
            clone_at_clause: None,
            shallow_clone: false,
            deep_clone: false,
            is_copy: false,
            leading_comments: Vec::new(),
            with_properties: Vec::new(),
            teradata_post_name_options: Vec::new(),
            with_data: None,
            with_statistics: None,
            teradata_indexes: Vec::new(),
            with_cte: None,
            properties: Vec::new(),
            partition_of: None,
            post_table_properties: Vec::new(),
            mysql_table_options: Vec::new(),
            tidb_table_options: Vec::new(),
            inherits: Vec::new(),
            on_property: None,
            copy_grants: false,
            using_template: None,
            rollup: None,
            uuid: None,
            with_partition_columns: Vec::new(),
            with_connection: None,
        }
    }
}

#[derive(
)]
pub enum SortOrder {
    Asc,
    Desc,
}

pub enum ConstraintType {
    NotNull,
    Null,
    PrimaryKey,
    Unique,
    Default,
    AutoIncrement,
    AutoRandom,
    Collate,
    Comment,
    References,
    Check,
    GeneratedAsIdentity,
    Tags,
    ComputedColumn,
    GeneratedAsRow,
    OnUpdate,
    Path,
    Encode,
}

pub struct ColumnDef {
    pub name: Identifier,
    pub data_type: DataType,
    pub nullable: Option<bool>,
    pub default: Option<Expression>,
    pub primary_key: bool,
    pub primary_key_order: Option<SortOrder>,
    pub unique: bool,
    pub unique_nulls_not_distinct: bool,
    pub auto_increment: bool,
    pub auto_random: Option<TiDBAutoRandom>,
    pub comment: Option<String>,
    pub constraints: Vec<ColumnConstraint>,
    pub constraint_order: Vec<ConstraintType>,
    pub format: Option<String>,
    pub title: Option<String>,
    pub inline_length: Option<u64>,
    pub compress: Option<Vec<Expression>>,
    pub character_set: Option<String>,
    pub uppercase: bool,
    pub casespecific: Option<bool>,
    pub auto_increment_start: Option<Box<Expression>>,
    pub auto_increment_increment: Option<Box<Expression>>,
    pub auto_increment_order: Option<bool>,
    pub unsigned: bool,
    pub zerofill: bool,
    pub on_update: Option<Expression>,
    pub visible: Option<bool>,
    pub unique_constraint_name: Option<String>,
    pub not_null_constraint_name: Option<String>,
    pub primary_key_constraint_name: Option<String>,
    pub check_constraint_name: Option<String>,
    pub options: Vec<Expression>,
    pub no_type: bool,
    pub encoding: Option<String>,
    pub codec: Option<String>,
    pub ephemeral: Option<Option<Box<Expression>>>,
    pub materialized_expr: Option<Box<Expression>>,
    pub alias_expr: Option<Box<Expression>>,
    pub ttl_expr: Option<Box<Expression>>,
    pub not_for_replication: bool,
}

impl ColumnDef {
    pub fn new(name: String, data_type: DataType) -> Self {
        Self {
            name: Identifier::new(name),
            data_type,
            nullable: None,
            default: None,
            primary_key: false,
            primary_key_order: None,
            unique: false,
            unique_nulls_not_distinct: false,
            auto_increment: false,
            auto_random: None,
            comment: None,
            constraints: Vec::new(),
            constraint_order: Vec::new(),
            format: None,
            title: None,
            inline_length: None,
            compress: None,
            character_set: None,
            uppercase: false,
            casespecific: None,
            auto_increment_start: None,
            auto_increment_increment: None,
            auto_increment_order: None,
            unsigned: false,
            zerofill: false,
            on_update: None,
            visible: None,
            unique_constraint_name: None,
            not_null_constraint_name: None,
            primary_key_constraint_name: None,
            check_constraint_name: None,
            options: Vec::new(),
            no_type: false,
            encoding: None,
            codec: None,
            ephemeral: None,
            materialized_expr: None,
            alias_expr: None,
            ttl_expr: None,
            not_for_replication: false,
        }
    }
}

pub enum ColumnConstraint {
    NotNull,
    Null,
    Unique,
    PrimaryKey,
    Default(Expression),
    Check(Expression),
    References(ForeignKeyRef),
    GeneratedAsIdentity(GeneratedAsIdentity),
    Collate(Identifier),
    Comment(String),
    Tags(Tags),
    ComputedColumn(ComputedColumn),
    GeneratedAsRow(GeneratedAsRow),
    Path(Expression),
}

pub struct ComputedColumn {
    pub expression: Box<Expression>,
    pub persisted: bool,
    pub not_null: bool,
    pub persistence_kind: Option<String>,
    pub data_type: Option<DataType>,
}

pub struct GeneratedAsRow {
    pub start: bool,
    pub hidden: bool,
}

pub struct GeneratedAsIdentity {
    pub always: bool,
    pub on_null: bool,
    pub start: Option<Box<Expression>>,
    pub increment: Option<Box<Expression>>,
    pub minvalue: Option<Box<Expression>>,
    pub maxvalue: Option<Box<Expression>>,
    pub cycle: Option<bool>,
}

#[derive(
)]
pub struct ConstraintModifiers {
    pub enforced: Option<bool>,
    pub deferrable: Option<bool>,
    pub initially_deferred: Option<bool>,
    pub norely: bool,
    pub rely: bool,
    pub using: Option<String>,
    pub using_before_columns: bool,
    pub comment: Option<String>,
    pub visible: Option<bool>,
    pub engine_attribute: Option<String>,
    pub with_parser: Option<String>,
    pub not_valid: bool,
    pub clustered: Option<String>,
    pub on_conflict: Option<String>,
    pub with_options: Vec<(String, String)>,
    pub on_filegroup: Option<Identifier>,
}

pub enum TableConstraint {
    PrimaryKey {
        name: Option<Identifier>,
        columns: Vec<Identifier>,
        timeseries_columns: Vec<Identifier>,
        include_columns: Vec<Identifier>,
        modifiers: ConstraintModifiers,
        has_constraint_keyword: bool,
    },
    Unique {
        name: Option<Identifier>,
        columns: Vec<Identifier>,
        columns_parenthesized: bool,
        modifiers: ConstraintModifiers,
        has_constraint_keyword: bool,
        nulls_not_distinct: bool,
    },
    ForeignKey {
        name: Option<Identifier>,
        columns: Vec<Identifier>,
        references: Option<ForeignKeyRef>,
        on_delete: Option<ReferentialAction>,
        on_update: Option<ReferentialAction>,
        modifiers: ConstraintModifiers,
    },
    Check {
        name: Option<Identifier>,
        expression: Expression,
        modifiers: ConstraintModifiers,
    },
    Assume {
        name: Option<Identifier>,
        expression: Expression,
    },
    Default {
        name: Option<Identifier>,
        expression: Expression,
        column: Identifier,
    },
    Index {
        name: Option<Identifier>,
        columns: Vec<Identifier>,
        key_parts: Vec<IndexKeyPart>,
        kind: Option<String>,
        modifiers: ConstraintModifiers,
        use_key_keyword: bool,
        expression: Option<Box<Expression>>,
        index_type: Option<Box<Expression>>,
        granularity: Option<Box<Expression>>,
    },
    Projection {
        name: Identifier,
        expression: Expression,
    },
    Like {
        source: TableRef,
        options: Vec<(LikeOptionAction, String)>,
    },
    PeriodForSystemTime {
        start_col: Identifier,
        end_col: Identifier,
    },
    Exclude {
        name: Option<Identifier>,
        using: Option<String>,
        elements: Vec<ExcludeElement>,
        include_columns: Vec<Identifier>,
        where_clause: Option<Box<Expression>>,
        with_params: Vec<(String, String)>,
        using_index_tablespace: Option<String>,
        modifiers: ConstraintModifiers,
    },
    Tags(Tags),
    InitiallyDeferred {
        deferred: bool,
    },
}

pub struct ExcludeElement {
    pub expression: String,
    pub operator: String,
}

#[derive(
)]
pub enum LikeOptionAction {
    Including,
    Excluding,
}

#[derive(
)]
pub enum MatchType {
    Full,
    Partial,
    Simple,
}

pub struct ForeignKeyRef {
    pub table: TableRef,
    pub columns: Vec<Identifier>,
    pub on_delete: Option<ReferentialAction>,
    pub on_update: Option<ReferentialAction>,
    pub on_update_first: bool,
    pub match_type: Option<MatchType>,
    pub match_after_actions: bool,
    pub constraint_name: Option<String>,
    pub deferrable: Option<bool>,
    pub has_foreign_key_keywords: bool,
}

#[derive(
)]
pub enum ReferentialAction {
    Cascade,
    SetNull,
    SetDefault,
    Restrict,
    NoAction,
}

pub struct DropTable {
    pub names: Vec<TableRef>,
    pub if_exists: bool,
    pub cascade: bool,
    pub cascade_constraints: bool,
    pub purge: bool,
    pub leading_comments: Vec<String>,
    pub object_id_args: Option<String>,
    pub sync: bool,
    pub iceberg: bool,
    pub restrict: bool,
}

impl DropTable {
    pub fn new(name: String) -> Self {
        Self {
            names: vec![TableRef::new(name)],
            if_exists: false,
            cascade: false,
            cascade_constraints: false,
            purge: false,
            leading_comments: Vec::new(),
            object_id_args: None,
            sync: false,
            iceberg: false,
            restrict: false,
        }
    }
}

pub struct Undrop {
    pub kind: String,
    pub name: TableRef,
    pub if_exists: bool,
    pub rename_to: Option<TableRef>,
}

pub enum SplitTablePartitionScope {
    Table,
    AllPartitions,
    Partitions { names: Vec<Identifier> },
}

pub enum SplitTableMode {
    Between {
        lower: Vec<Expression>,
        upper: Vec<Expression>,
        regions: u64,
    },
    By {
        points: Vec<Vec<Expression>>,
    },
}

pub struct SplitTable {
    pub table: TableRef,
    pub partition_scope: SplitTablePartitionScope,
    pub index: Option<Identifier>,
    pub mode: SplitTableMode,
}

pub struct FlashbackTable {
    pub table: TableRef,
    pub rename_to: Option<Identifier>,
}

pub struct AlterTable {
    pub name: TableRef,
    pub actions: Vec<AlterTableAction>,
    pub if_exists: bool,
    pub algorithm: Option<String>,
    pub lock: Option<String>,
    pub with_check: Option<String>,
    pub partition: Option<Vec<(Identifier, Expression)>>,
    pub on_cluster: Option<OnCluster>,
    pub table_modifier: Option<String>,
}

impl AlterTable {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            actions: Vec::new(),
            if_exists: false,
            algorithm: None,
            lock: None,
            with_check: None,
            partition: None,
            on_cluster: None,
            table_modifier: None,
        }
    }
}

pub enum ColumnPosition {
    First,
    After(Identifier),
}

pub enum AlterTableAction {
    AddColumn {
        column: ColumnDef,
        if_not_exists: bool,
        position: Option<ColumnPosition>,
    },
    DropColumn {
        name: Identifier,
        if_exists: bool,
        cascade: bool,
    },
    RenameColumn {
        old_name: Identifier,
        new_name: Identifier,
        if_exists: bool,
    },
    AlterColumn {
        name: Identifier,
        action: AlterColumnAction,
        use_modify_keyword: bool,
    },
    ModifyColumn {
        column: ColumnDef,
        if_exists: bool,
        position: Option<ColumnPosition>,
    },
    RenameTable(TableRef),
    AddConstraint(TableConstraint),
    DropConstraint {
        name: Identifier,
        if_exists: bool,
    },
    DropForeignKey {
        name: Identifier,
    },
    DropPartition {
        partitions: Vec<Vec<(Identifier, Expression)>>,
        if_exists: bool,
    },
    AddPartition {
        partition: Expression,
        if_not_exists: bool,
        location: Option<Expression>,
    },
    Delete {
        where_clause: Expression,
    },
    SwapWith(TableRef),
    SetProperty {
        properties: Vec<(String, Expression)>,
    },
    UnsetProperty {
        properties: Vec<String>,
    },
    ClusterBy {
        expressions: Vec<Expression>,
    },
    SetTag {
        expressions: Vec<(String, Expression)>,
    },
    UnsetTag {
        names: Vec<String>,
    },
    SetOptions {
        expressions: Vec<Expression>,
    },
    AlterIndex {
        name: Identifier,
        visible: bool,
    },
    SetAttribute {
        attribute: String,
    },
    SetStageFileFormat {
        options: Option<Expression>,
    },
    SetStageCopyOptions {
        options: Option<Expression>,
    },
    AddColumns {
        columns: Vec<ColumnDef>,
        cascade: bool,
    },
    DropColumns {
        names: Vec<Identifier>,
    },
    ChangeColumn {
        old_name: Identifier,
        new_name: Identifier,
        data_type: Option<DataType>,
        comment: Option<String>,
        cascade: bool,
    },
    AlterSortKey {
        this: Option<String>,
        expressions: Vec<Expression>,
        compound: bool,
    },
    AlterDistStyle {
        style: String,
        distkey: Option<Identifier>,
    },
    SetTableProperties {
        properties: Vec<(Expression, Expression)>,
    },
    SetLocation {
        location: String,
    },
    SetFileFormat {
        format: String,
    },
    ReplacePartition {
        partition: Expression,
        source: Option<Box<Expression>>,
    },
    SetTiDBTableOption {
        option: TiDBTableOption,
        force: bool,
    },
    RemoveTiDBTtl {
        executable_comment: bool,
    },
    Raw {
        sql: String,
    },
}

pub enum AlterColumnAction {
    SetDataType {
        data_type: DataType,
        using: Option<Expression>,
        collate: Option<String>,
    },
    SetDefault(Expression),
    DropDefault,
    SetNotNull,
    DropNotNull,
    Comment(String),
    SetVisible,
    SetInvisible,
}

pub struct CreateIndex {
    pub name: Identifier,
    pub table: TableRef,
    pub columns: Vec<IndexColumn>,
    pub key_parts: Vec<IndexKeyPart>,
    pub unique: bool,
    pub if_not_exists: bool,
    pub using: Option<String>,
    pub clustered: Option<String>,
    pub concurrently: bool,
    pub where_clause: Option<Box<Expression>>,
    pub include_columns: Vec<Identifier>,
    pub with_options: Vec<(String, String)>,
    pub on_filegroup: Option<String>,
}

impl CreateIndex {
    pub fn new(name: String, table: String) -> Self {
        Self {
            name: Identifier::new(name),
            table: TableRef::new(table),
            columns: Vec::new(),
            key_parts: Vec::new(),
            unique: false,
            if_not_exists: false,
            using: None,
            clustered: None,
            concurrently: false,
            where_clause: None,
            include_columns: Vec::new(),
            with_options: Vec::new(),
            on_filegroup: None,
        }
    }
}

pub struct IndexColumn {
    pub column: Identifier,
    pub desc: bool,
    pub asc: bool,
    pub nulls_first: Option<bool>,
    pub opclass: Option<String>,
}

pub struct IndexKeyPart {
    pub expression: Box<Expression>,
    pub prefix_length: Option<String>,
    pub desc: bool,
    pub asc: bool,
    pub nulls_first: Option<bool>,
    pub opclass: Option<String>,
}

pub struct DropIndex {
    pub name: TableRef,
    pub table: Option<TableRef>,
    pub if_exists: bool,
    pub concurrently: bool,
}

impl DropIndex {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            table: None,
            if_exists: false,
            concurrently: false,
        }
    }
}

pub struct ViewColumn {
    pub name: Identifier,
    pub comment: Option<String>,
    pub options: Vec<Expression>,
}

impl ViewColumn {
    pub fn new(name: String) -> Self {
        Self {
            name: Identifier::new(name),
            comment: None,
            options: Vec::new(),
        }
    }

    pub fn with_comment(name: String, comment: String) -> Self {
        Self {
            name: Identifier::new(name),
            comment: Some(comment.into()),
            options: Vec::new(),
        }
    }
}

pub struct CreateView {
    pub name: TableRef,
    pub columns: Vec<ViewColumn>,
    pub query: Expression,
    pub or_replace: bool,
    pub or_alter: bool,
    pub if_not_exists: bool,
    pub materialized: bool,
    pub temporary: bool,
    pub secure: bool,
    pub algorithm: Option<String>,
    pub definer: Option<String>,
    pub security: Option<FunctionSecurity>,
    pub security_sql_style: bool,
    pub security_after_name: bool,
    pub query_parenthesized: bool,
    pub locking_mode: Option<String>,
    pub locking_access: Option<String>,
    pub copy_grants: bool,
    pub comment: Option<String>,
    pub row_access_policy: Option<String>,
    pub tags: Vec<(String, String)>,
    pub options: Vec<Expression>,
    pub build: Option<String>,
    pub refresh: Option<Box<RefreshTriggerProperty>>,
    pub schema: Option<Box<Schema>>,
    pub unique_key: Option<Box<UniqueKeyProperty>>,
    pub no_schema_binding: bool,
    pub auto_refresh: Option<bool>,
    pub clickhouse_population: Option<String>,
    pub on_cluster: Option<OnCluster>,
    pub to_table: Option<TableRef>,
    pub table_properties: Vec<Expression>,
}

impl CreateView {
    pub fn new(name: String, query: Expression) -> Self {
        Self {
            name: TableRef::new(name),
            columns: Vec::new(),
            query,
            or_replace: false,
            or_alter: false,
            if_not_exists: false,
            materialized: false,
            temporary: false,
            secure: false,
            algorithm: None,
            definer: None,
            security: None,
            security_sql_style: true,
            security_after_name: false,
            query_parenthesized: false,
            locking_mode: None,
            locking_access: None,
            copy_grants: false,
            comment: None,
            row_access_policy: None,
            tags: Vec::new(),
            options: Vec::new(),
            build: None,
            refresh: None,
            schema: None,
            unique_key: None,
            no_schema_binding: false,
            auto_refresh: None,
            clickhouse_population: None,
            on_cluster: None,
            to_table: None,
            table_properties: Vec::new(),
        }
    }
}

pub struct DropView {
    pub name: TableRef,
    pub if_exists: bool,
    pub materialized: bool,
}

impl DropView {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            if_exists: false,
            materialized: false,
        }
    }
}

pub struct Truncate {
    pub target: TruncateTarget,
    pub if_exists: bool,
    pub table: TableRef,
    pub on_cluster: Option<OnCluster>,
    pub cascade: bool,
    pub extra_tables: Vec<TruncateTableEntry>,
    pub identity: Option<TruncateIdentity>,
    pub restrict: bool,
    pub partition: Option<Box<Expression>>,
}

pub struct TruncateTableEntry {
    pub table: TableRef,
    pub star: bool,
}

#[derive(
)]
pub enum TruncateTarget {
    Table,
    Database,
}

impl Default for TruncateTarget {
    fn default() -> Self {
        TruncateTarget::Table
    }
}

#[derive(
)]
pub enum TruncateIdentity {
    Restart,
    Continue,
}

impl Truncate {
    pub fn new(table: String) -> Self {
        Self {
            target: TruncateTarget::Table,
            if_exists: false,
            table: TableRef::new(table),
            on_cluster: None,
            cascade: false,
            extra_tables: Vec::new(),
            identity: None,
            restrict: false,
            partition: None,
        }
    }
}

pub struct Use {
    pub kind: Option<UseKind>,
    pub this: Identifier,
}

#[derive(
)]
pub enum UseKind {
    Database,
    Schema,
    Role,
    Warehouse,
    Catalog,
    SecondaryRoles,
}

pub struct SetStatement {
    pub items: Vec<SetItem>,
}

pub struct SetItem {
    pub name: Expression,
    pub value: Expression,
    pub kind: Option<String>,
    pub no_equals: bool,
}

pub struct Cache {
    pub table: Identifier,
    pub lazy: bool,
    pub options: Vec<(Expression, Expression)>,
    pub query: Option<Expression>,
}

pub struct Uncache {
    pub table: Identifier,
    pub if_exists: bool,
}

pub struct LoadData {
    pub local: bool,
    pub inpath: String,
    pub overwrite: bool,
    pub table: Expression,
    pub partition: Vec<(Identifier, Expression)>,
    pub input_format: Option<String>,
}

pub struct Pragma {
    pub schema: Option<Identifier>,
    pub name: Identifier,
    pub value: Option<Expression>,
    pub args: Vec<Expression>,
    pub use_assignment_syntax: bool,
}

pub struct Privilege {
    pub name: String,
    pub columns: Vec<String>,
}

pub struct GrantPrincipal {
    pub name: Identifier,
    pub is_role: bool,
    pub is_group: bool,
    pub is_share: bool,
}

pub struct Grant {
    pub privileges: Vec<Privilege>,
    pub kind: Option<String>,
    pub securable: Identifier,
    pub function_params: Vec<String>,
    pub principals: Vec<GrantPrincipal>,
    pub grant_option: bool,
    pub as_principal: Option<Identifier>,
}

pub struct Revoke {
    pub privileges: Vec<Privilege>,
    pub kind: Option<String>,
    pub securable: Identifier,
    pub function_params: Vec<String>,
    pub principals: Vec<GrantPrincipal>,
    pub grant_option: bool,
    pub cascade: bool,
    pub restrict: bool,
}

pub struct Comment {
    pub this: Expression,
    pub kind: String,
    pub expression: Expression,
    pub exists: bool,
    pub materialized: bool,
}


pub struct AlterView {
    pub name: TableRef,
    pub actions: Vec<AlterViewAction>,
    pub algorithm: Option<String>,
    pub definer: Option<String>,
    pub sql_security: Option<String>,
    pub with_option: Option<String>,
    pub columns: Vec<ViewColumn>,
}

pub enum AlterViewAction {
    Rename(TableRef),
    OwnerTo(Identifier),
    SetSchema(Identifier),
    SetAuthorization(String),
    AlterColumn {
        name: Identifier,
        action: AlterColumnAction,
    },
    AsSelect(Box<Expression>),
    SetTblproperties(Vec<(String, String)>),
    UnsetTblproperties(Vec<String>),
}

impl AlterView {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            actions: Vec::new(),
            algorithm: None,
            definer: None,
            sql_security: None,
            with_option: None,
            columns: Vec::new(),
        }
    }
}

pub struct AlterIndex {
    pub name: Identifier,
    pub table: Option<TableRef>,
    pub actions: Vec<AlterIndexAction>,
}

pub enum AlterIndexAction {
    Rename(Identifier),
    SetTablespace(Identifier),
    Visible(bool),
}

impl AlterIndex {
    pub fn new(name: String) -> Self {
        Self {
            name: Identifier::new(name),
            table: None,
            actions: Vec::new(),
        }
    }
}

pub struct CreateSchema {
    pub name: Vec<Identifier>,
    pub if_not_exists: bool,
    pub authorization: Option<Identifier>,
    pub clone_from: Option<Vec<Identifier>>,
    pub at_clause: Option<Expression>,
    pub properties: Vec<Expression>,
    pub leading_comments: Vec<String>,
}

impl CreateSchema {
    pub fn new(name: String) -> Self {
        Self {
            name: vec![Identifier::new(name)],
            if_not_exists: false,
            authorization: None,
            clone_from: None,
            at_clause: None,
            properties: Vec::new(),
            leading_comments: Vec::new(),
        }
    }
}

pub struct DropSchema {
    pub name: Identifier,
    pub if_exists: bool,
    pub cascade: bool,
}

impl DropSchema {
    pub fn new(name: String) -> Self {
        Self {
            name: Identifier::new(name),
            if_exists: false,
            cascade: false,
        }
    }
}

pub struct DropNamespace {
    pub name: Identifier,
    pub if_exists: bool,
    pub cascade: bool,
}

impl DropNamespace {
    pub fn new(name: String) -> Self {
        Self {
            name: Identifier::new(name),
            if_exists: false,
            cascade: false,
        }
    }
}

pub struct CreateDatabase {
    pub name: Identifier,
    pub if_not_exists: bool,
    pub options: Vec<DatabaseOption>,
    pub clone_from: Option<Identifier>,
    pub at_clause: Option<Expression>,
}

pub enum DatabaseOption {
    CharacterSet(String),
    Collate(String),
    Owner(Identifier),
    Template(Identifier),
    Encoding(String),
    Location(String),
}

impl CreateDatabase {
    pub fn new(name: String) -> Self {
        Self {
            name: Identifier::new(name),
            if_not_exists: false,
            options: Vec::new(),
            clone_from: None,
            at_clause: None,
        }
    }
}

pub struct DropDatabase {
    pub name: Identifier,
    pub if_exists: bool,
    pub sync: bool,
}

impl DropDatabase {
    pub fn new(name: String) -> Self {
        Self {
            name: Identifier::new(name),
            if_exists: false,
            sync: false,
        }
    }
}

pub struct CreateFunction {
    pub name: TableRef,
    pub parameters: Vec<FunctionParameter>,
    pub return_type: Option<DataType>,
    pub body: Option<FunctionBody>,
    pub or_replace: bool,
    pub or_alter: bool,
    pub if_not_exists: bool,
    pub temporary: bool,
    pub language: Option<String>,
    pub deterministic: Option<bool>,
    pub returns_null_on_null_input: Option<bool>,
    pub security: Option<FunctionSecurity>,
    pub has_parens: bool,
    pub sql_data_access: Option<SqlDataAccess>,
    pub returns_table_body: Option<String>,
    pub language_first: bool,
    pub set_options: Vec<FunctionSetOption>,
    pub strict: bool,
    pub options: Vec<Expression>,
    pub is_table_function: bool,
    pub property_order: Vec<FunctionPropertyKind>,
    pub using_resources: Vec<FunctionUsingResource>,
    pub environment: Vec<Expression>,
    pub handler: Option<String>,
    pub handler_uses_eq: bool,
    pub runtime_version: Option<String>,
    pub packages: Option<Vec<String>>,
    pub parameter_style: Option<String>,
}

pub struct FunctionSetOption {
    pub name: String,
    pub value: FunctionSetValue,
}

pub enum FunctionSetValue {
    Value { value: String, use_to: bool },
    FromCurrent,
}

#[derive(
)]
pub enum SqlDataAccess {
    NoSql,
    ContainsSql,
    ReadsSqlData,
    ModifiesSqlData,
}

#[derive(
)]
pub enum FunctionPropertyKind {
    Set,
    As,
    Using,
    Language,
    Determinism,
    NullInput,
    Security,
    SqlDataAccess,
    Options,
    Environment,
    Handler,
    RuntimeVersion,
    Packages,
    ParameterStyle,
}

pub struct FunctionUsingResource {
    pub kind: String,
    pub uri: String,
}

pub struct FunctionParameter {
    pub name: Option<Identifier>,
    pub data_type: DataType,
    pub mode: Option<ParameterMode>,
    pub default: Option<Expression>,
    pub mode_text: Option<String>,
}

#[derive(
)]
pub enum ParameterMode {
    In,
    Out,
    InOut,
    Variadic,
}

pub enum FunctionBody {
    Block(String),
    StringLiteral(String),
    Expression(Expression),
    External(String),
    Return(Expression),
    Statements(Vec<Expression>),
    DollarQuoted {
        content: String,
        tag: Option<String>,
    },
    RawBlock(String),
}

#[derive(
)]
pub enum FunctionSecurity {
    Definer,
    Invoker,
    None,
}

impl CreateFunction {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            parameters: Vec::new(),
            return_type: None,
            body: None,
            or_replace: false,
            or_alter: false,
            if_not_exists: false,
            temporary: false,
            language: None,
            deterministic: None,
            returns_null_on_null_input: None,
            security: None,
            has_parens: true,
            sql_data_access: None,
            returns_table_body: None,
            language_first: false,
            set_options: Vec::new(),
            strict: false,
            options: Vec::new(),
            is_table_function: false,
            property_order: Vec::new(),
            using_resources: Vec::new(),
            environment: Vec::new(),
            handler: None,
            handler_uses_eq: false,
            runtime_version: None,
            packages: None,
            parameter_style: None,
        }
    }
}

pub struct DropFunction {
    pub name: TableRef,
    pub parameters: Option<Vec<DataType>>,
    pub if_exists: bool,
    pub cascade: bool,
}

impl DropFunction {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            parameters: None,
            if_exists: false,
            cascade: false,
        }
    }
}

pub struct CreateProcedure {
    pub name: TableRef,
    pub parameters: Vec<FunctionParameter>,
    pub body: Option<FunctionBody>,
    pub or_replace: bool,
    pub or_alter: bool,
    pub if_not_exists: bool,
    pub language: Option<String>,
    pub security: Option<FunctionSecurity>,
    pub return_type: Option<DataType>,
    pub execute_as: Option<String>,
    pub with_options: Vec<String>,
    pub has_parens: bool,
    pub use_proc_keyword: bool,
}

impl CreateProcedure {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            parameters: Vec::new(),
            body: None,
            or_replace: false,
            or_alter: false,
            if_not_exists: false,
            language: None,
            security: None,
            return_type: None,
            execute_as: None,
            with_options: Vec::new(),
            has_parens: true,
            use_proc_keyword: false,
        }
    }
}

pub struct DropProcedure {
    pub name: TableRef,
    pub parameters: Option<Vec<DataType>>,
    pub if_exists: bool,
    pub cascade: bool,
}

impl DropProcedure {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            parameters: None,
            if_exists: false,
            cascade: false,
        }
    }
}

pub enum SeqPropKind {
    Start,
    Increment,
    Minvalue,
    Maxvalue,
    Cache,
    NoCache,
    Cycle,
    NoCycle,
    OwnedBy,
    Order,
    NoOrder,
    Comment,
    Sharing,
    Keep,
    NoKeep,
    Scale,
    NoScale,
    Shard,
    NoShard,
    Session,
    Global,
    NoCacheWord,
    NoCycleWord,
    NoMinvalueWord,
    NoMaxvalueWord,
}

pub struct CreateSynonym {
    pub name: TableRef,
    pub target: TableRef,
}

pub struct CreateSequence {
    pub name: TableRef,
    pub if_not_exists: bool,
    pub temporary: bool,
    pub or_replace: bool,
    pub as_type: Option<DataType>,
    pub increment: Option<i64>,
    pub minvalue: Option<SequenceBound>,
    pub maxvalue: Option<SequenceBound>,
    pub start: Option<i64>,
    pub cache: Option<i64>,
    pub cycle: bool,
    pub owned_by: Option<TableRef>,
    pub owned_by_none: bool,
    pub order: Option<bool>,
    pub comment: Option<String>,
    pub sharing: Option<String>,
    pub scale_modifier: Option<String>,
    pub shard_modifier: Option<String>,
    pub property_order: Vec<SeqPropKind>,
}

pub enum SequenceBound {
    Value(i64),
    None,
}

impl CreateSequence {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            if_not_exists: false,
            temporary: false,
            or_replace: false,
            as_type: None,
            increment: None,
            minvalue: None,
            maxvalue: None,
            start: None,
            cache: None,
            cycle: false,
            owned_by: None,
            owned_by_none: false,
            order: None,
            comment: None,
            sharing: None,
            scale_modifier: None,
            shard_modifier: None,
            property_order: Vec::new(),
        }
    }
}

pub struct DropSequence {
    pub name: TableRef,
    pub if_exists: bool,
    pub cascade: bool,
}

impl DropSequence {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            if_exists: false,
            cascade: false,
        }
    }
}

pub struct AlterSequence {
    pub name: TableRef,
    pub if_exists: bool,
    pub increment: Option<i64>,
    pub minvalue: Option<SequenceBound>,
    pub maxvalue: Option<SequenceBound>,
    pub start: Option<i64>,
    pub restart: Option<Option<i64>>,
    pub cache: Option<i64>,
    pub cycle: Option<bool>,
    pub owned_by: Option<Option<TableRef>>,
}

impl AlterSequence {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            if_exists: false,
            increment: None,
            minvalue: None,
            maxvalue: None,
            start: None,
            restart: None,
            cache: None,
            cycle: None,
            owned_by: None,
        }
    }
}

pub struct CreateTrigger {
    pub name: Identifier,
    pub table: TableRef,
    pub timing: TriggerTiming,
    pub events: Vec<TriggerEvent>,
    pub for_each: Option<TriggerForEach>,
    pub when: Option<Expression>,
    pub when_paren: bool,
    pub body: TriggerBody,
    pub or_replace: bool,
    pub or_alter: bool,
    pub constraint: bool,
    pub deferrable: Option<bool>,
    pub initially_deferred: Option<bool>,
    pub referencing: Option<TriggerReferencing>,
}

#[derive(
)]
pub enum TriggerTiming {
    Before,
    After,
    InsteadOf,
}

pub enum TriggerEvent {
    Insert,
    Update(Option<Vec<Identifier>>),
    Delete,
    Truncate,
}

#[derive(
)]
pub enum TriggerForEach {
    Row,
    Statement,
}

pub enum TriggerBody {
    Execute {
        function: TableRef,
        args: Vec<Expression>,
    },
    Block(String),
}

pub struct TriggerReferencing {
    pub old_table: Option<Identifier>,
    pub new_table: Option<Identifier>,
    pub old_row: Option<Identifier>,
    pub new_row: Option<Identifier>,
}

impl CreateTrigger {
    pub fn new(name: String, table: String) -> Self {
        Self {
            name: Identifier::new(name),
            table: TableRef::new(table),
            timing: TriggerTiming::Before,
            events: Vec::new(),
            for_each: Some(TriggerForEach::Row),
            when: None,
            when_paren: false,
            body: TriggerBody::Execute {
                function: TableRef::new(String::new()),
                args: Vec::new(),
            },
            or_replace: false,
            or_alter: false,
            constraint: false,
            deferrable: None,
            initially_deferred: None,
            referencing: None,
        }
    }
}

pub struct DropTrigger {
    pub name: Identifier,
    pub table: Option<TableRef>,
    pub if_exists: bool,
    pub cascade: bool,
}

impl DropTrigger {
    pub fn new(name: String) -> Self {
        Self {
            name: Identifier::new(name),
            table: None,
            if_exists: false,
            cascade: false,
        }
    }
}

pub struct CreateType {
    pub name: TableRef,
    pub definition: TypeDefinition,
    pub if_not_exists: bool,
}

pub enum TypeDefinition {
    Enum(Vec<String>),
    Composite(Vec<TypeAttribute>),
    Range {
        subtype: DataType,
        subtype_diff: Option<String>,
        canonical: Option<String>,
    },
    Base {
        input: String,
        output: String,
        internallength: Option<i32>,
    },
    Domain {
        base_type: DataType,
        default: Option<Expression>,
        constraints: Vec<DomainConstraint>,
    },
}

pub struct TypeAttribute {
    pub name: Identifier,
    pub data_type: DataType,
    pub collate: Option<Identifier>,
}

pub struct DomainConstraint {
    pub name: Option<Identifier>,
    pub check: Expression,
}

impl CreateType {
    pub fn new_enum(name: String, values: Vec<String>) -> Self {
        Self {
            name: TableRef::new(name),
            definition: TypeDefinition::Enum(values),
            if_not_exists: false,
        }
    }

    pub fn new_composite(name: String, attributes: Vec<TypeAttribute>) -> Self {
        Self {
            name: TableRef::new(name),
            definition: TypeDefinition::Composite(attributes),
            if_not_exists: false,
        }
    }
}

pub struct DropType {
    pub name: TableRef,
    pub if_exists: bool,
    pub cascade: bool,
}

impl DropType {
    pub fn new(name: String) -> Self {
        Self {
            name: TableRef::new(name),
            if_exists: false,
            cascade: false,
        }
    }
}

pub struct Describe {
    pub target: Expression,
    pub extended: bool,
    pub formatted: bool,
    pub kind: Option<String>,
    pub properties: Vec<(String, String)>,
    pub style: Option<String>,
    pub partition: Option<Box<Expression>>,
    pub leading_comments: Vec<String>,
    pub as_json: bool,
    pub params: Vec<String>,
}

impl Describe {
    pub fn new(target: Expression) -> Self {
        Self {
            target,
            extended: false,
            formatted: false,
            kind: None,
            properties: Vec::new(),
            style: None,
            partition: None,
            leading_comments: Vec::new(),
            as_json: false,
            params: Vec::new(),
        }
    }
}

pub struct Show {
    pub this: String,
    pub terse: bool,
    pub history: bool,
    pub like: Option<Expression>,
    pub scope_kind: Option<String>,
    pub scope: Option<Expression>,
    pub starts_with: Option<Expression>,
    pub limit: Option<Box<Limit>>,
    pub from: Option<Expression>,
    pub where_clause: Option<Expression>,
    pub for_target: Option<Expression>,
    pub db: Option<Expression>,
    pub target: Option<Expression>,
    pub mutex: Option<bool>,
    pub privileges: Vec<String>,
}

impl Show {
    pub fn new(this: String) -> Self {
        Self {
            this: this.into(),
            terse: false,
            history: false,
            like: None,
            scope_kind: None,
            scope: None,
            starts_with: None,
            limit: None,
            from: None,
            where_clause: None,
            for_target: None,
            db: None,
            target: None,
            mutex: None,
            privileges: Vec::new(),
        }
    }
}

pub struct Paren {
    pub this: Expression,
    pub trailing_comments: Vec<String>,
}

pub struct Annotated {
    pub this: Expression,
    pub trailing_comments: Vec<String>,
}


pub struct Refresh {
    pub this: Box<Expression>,
    pub kind: String,
}

pub struct LockingStatement {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct SequenceProperties {
    pub increment: Option<Box<Expression>>,
    pub minvalue: Option<Box<Expression>>,
    pub maxvalue: Option<Box<Expression>>,
    pub cache: Option<Box<Expression>>,
    pub start: Option<Box<Expression>>,
    pub owned: Option<Box<Expression>>,
    pub options: Vec<Expression>,
}

pub struct TruncateTable {
    pub expressions: Vec<Expression>,
    pub is_database: Option<Box<Expression>>,
    pub exists: bool,
    pub only: Option<Box<Expression>>,
    pub cluster: Option<Box<Expression>>,
    pub identity: Option<Box<Expression>>,
    pub option: Option<Box<Expression>>,
    pub partition: Option<Box<Expression>>,
}

pub struct Clone {
    pub this: Box<Expression>,
    pub shallow: Option<Box<Expression>>,
    pub copy: Option<Box<Expression>>,
}

pub struct Attach {
    pub this: Box<Expression>,
    pub exists: bool,
    pub expressions: Vec<Expression>,
}

pub struct Detach {
    pub this: Box<Expression>,
    pub exists: bool,
}

pub struct Install {
    pub this: Box<Expression>,
    pub from_: Option<Box<Expression>>,
    pub force: Option<Box<Expression>>,
}

pub struct Summarize {
    pub this: Box<Expression>,
    pub table: Option<Box<Expression>>,
}

pub struct Declare {
    pub expressions: Vec<Expression>,
    pub replace: bool,
}

pub struct DeclareItem {
    pub this: Box<Expression>,
    pub kind: Option<String>,
    pub default: Option<Box<Expression>>,
    pub has_as: bool,
    pub additional_names: Vec<Expression>,
}

pub struct Set {
    pub expressions: Vec<Expression>,
    pub unset: Option<Box<Expression>>,
    pub tag: Option<Box<Expression>>,
}

pub struct Heredoc {
    pub this: Box<Expression>,
    pub tag: Option<Box<Expression>>,
}

pub struct QueryBand {
    pub this: Box<Expression>,
    pub scope: Option<Box<Expression>>,
    pub update: Option<Box<Expression>>,
}

pub struct UserDefinedFunction {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
    pub wrapped: Option<Box<Expression>>,
}

pub struct RecursiveWithSearch {
    pub kind: String,
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub using: Option<Box<Expression>>,
}

pub struct ProjectionDef {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct TableAlias {
    pub this: Option<Box<Expression>>,
    pub columns: Vec<Expression>,
}

pub struct ByteString {
    pub this: Box<Expression>,
    pub is_bytes: Option<Box<Expression>>,
}

pub struct HexStringExpr {
    pub this: Box<Expression>,
    pub is_integer: Option<bool>,
}

pub struct UnicodeString {
    pub this: Box<Expression>,
    pub escape: Option<Box<Expression>>,
}

pub struct AlterColumn {
    pub this: Box<Expression>,
    pub dtype: Option<Box<Expression>>,
    pub collate: Option<Box<Expression>>,
    pub using: Option<Box<Expression>>,
    pub default: Option<Box<Expression>>,
    pub drop: Option<Box<Expression>>,
    pub comment: Option<Box<Expression>>,
    pub allow_null: Option<Box<Expression>>,
    pub visible: Option<Box<Expression>>,
    pub rename_to: Option<Box<Expression>>,
}

pub struct AlterSortKey {
    pub this: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
    pub compound: Option<Box<Expression>>,
}

pub struct AlterSet {
    pub expressions: Vec<Expression>,
    pub option: Option<Box<Expression>>,
    pub tablespace: Option<Box<Expression>>,
    pub access_method: Option<Box<Expression>>,
    pub file_format: Option<Box<Expression>>,
    pub copy_options: Option<Box<Expression>>,
    pub tag: Option<Box<Expression>>,
    pub location: Option<Box<Expression>>,
}

pub struct RenameColumn {
    pub this: Box<Expression>,
    pub to: Option<Box<Expression>>,
    pub exists: bool,
}

pub struct Comprehension {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub position: Option<Box<Expression>>,
    pub iterator: Option<Box<Expression>>,
    pub condition: Option<Box<Expression>>,
}

pub struct MergeTreeTTLAction {
    pub this: Box<Expression>,
    pub delete: Option<Box<Expression>>,
    pub recompress: Option<Box<Expression>>,
    pub to_disk: Option<Box<Expression>>,
    pub to_volume: Option<Box<Expression>>,
}

pub struct MergeTreeTTL {
    pub expressions: Vec<Expression>,
    pub where_: Option<Box<Expression>>,
    pub group: Option<Box<Expression>>,
    pub aggregates: Option<Box<Expression>>,
}

pub struct IndexConstraintOption {
    pub key_block_size: Option<Box<Expression>>,
    pub using: Option<Box<Expression>>,
    pub parser: Option<Box<Expression>>,
    pub comment: Option<Box<Expression>>,
    pub visible: Option<Box<Expression>>,
    pub engine_attr: Option<Box<Expression>>,
    pub secondary_engine_attr: Option<Box<Expression>>,
}

pub struct PeriodForSystemTimeConstraint {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct CaseSpecificColumnConstraint {
    pub not_: Option<Box<Expression>>,
}

pub struct CharacterSetColumnConstraint {
    pub this: Box<Expression>,
}

pub struct CheckColumnConstraint {
    pub this: Box<Expression>,
    pub enforced: Option<Box<Expression>>,
}

pub struct AssumeColumnConstraint {
    pub this: Box<Expression>,
}

pub struct CompressColumnConstraint {
    pub this: Option<Box<Expression>>,
}

pub struct DateFormatColumnConstraint {
    pub this: Box<Expression>,
}

pub struct EphemeralColumnConstraint {
    pub this: Option<Box<Expression>>,
}

pub struct WithOperator {
    pub this: Box<Expression>,
    pub op: String,
}

pub struct GeneratedAsIdentityColumnConstraint {
    pub this: Option<Box<Expression>>,
    pub expression: Option<Box<Expression>>,
    pub on_null: Option<Box<Expression>>,
    pub start: Option<Box<Expression>>,
    pub increment: Option<Box<Expression>>,
    pub minvalue: Option<Box<Expression>>,
    pub maxvalue: Option<Box<Expression>>,
    pub cycle: Option<Box<Expression>>,
    pub order: Option<Box<Expression>>,
}

pub struct AutoIncrementColumnConstraint;

pub struct CommentColumnConstraint;

pub struct GeneratedAsRowColumnConstraint {
    pub start: Option<Box<Expression>>,
    pub hidden: Option<Box<Expression>>,
}

pub struct IndexColumnConstraint {
    pub this: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
    pub kind: Option<String>,
    pub index_type: Option<Box<Expression>>,
    pub options: Vec<Expression>,
    pub expression: Option<Box<Expression>>,
    pub granularity: Option<Box<Expression>>,
}

pub struct MaskingPolicyColumnConstraint {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct NotNullColumnConstraint {
    pub allow_null: Option<Box<Expression>>,
}

pub struct DefaultColumnConstraint {
    pub this: Box<Expression>,
    pub for_column: Option<Identifier>,
}

pub struct PrimaryKeyColumnConstraint {
    pub desc: Option<Box<Expression>>,
    pub options: Vec<Expression>,
}

pub struct UniqueColumnConstraint {
    pub this: Option<Box<Expression>>,
    pub index_type: Option<Box<Expression>>,
    pub on_conflict: Option<Box<Expression>>,
    pub nulls: Option<Box<Expression>>,
    pub options: Vec<Expression>,
}

pub struct WatermarkColumnConstraint {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct ComputedColumnConstraint {
    pub this: Box<Expression>,
    pub persisted: Option<Box<Expression>>,
    pub not_null: Option<Box<Expression>>,
    pub data_type: Option<Box<Expression>>,
}

pub struct InOutColumnConstraint {
    pub input_: Option<Box<Expression>>,
    pub output: Option<Box<Expression>>,
}

pub struct PathColumnConstraint {
    pub this: Box<Expression>,
}

pub struct Constraint {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct Export {
    pub this: Box<Expression>,
    pub connection: Option<Box<Expression>>,
    pub options: Vec<Expression>,
}

pub struct Filter {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct Changes {
    pub information: Option<Box<Expression>>,
    pub at_before: Option<Box<Expression>>,
    pub end: Option<Box<Expression>>,
}

pub struct Directory {
    pub this: Box<Expression>,
    pub local: Option<Box<Expression>>,
    pub row_format: Option<Box<Expression>>,
}

pub struct ForeignKey {
    pub expressions: Vec<Expression>,
    pub reference: Option<Box<Expression>>,
    pub delete: Option<Box<Expression>>,
    pub update: Option<Box<Expression>>,
    pub options: Vec<Expression>,
}

pub struct ColumnPrefix {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct PrimaryKey {
    pub this: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
    pub options: Vec<Expression>,
    pub include: Option<Box<Expression>>,
}

pub struct IntoClause {
    pub this: Option<Box<Expression>>,
    pub temporary: bool,
    pub unlogged: Option<Box<Expression>>,
    pub bulk_collect: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
}

pub struct JoinHint {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct Opclass {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct Index {
    pub this: Option<Box<Expression>>,
    pub table: Option<Box<Expression>>,
    pub unique: bool,
    pub primary: Option<Box<Expression>>,
    pub amp: Option<Box<Expression>>,
    pub params: Vec<Expression>,
}

pub struct IndexParameters {
    pub using: Option<Box<Expression>>,
    pub include: Option<Box<Expression>>,
    pub columns: Vec<Expression>,
    pub with_storage: Option<Box<Expression>>,
    pub partition_by: Option<Box<Expression>>,
    pub tablespace: Option<Box<Expression>>,
    pub where_: Option<Box<Expression>>,
    pub on: Option<Box<Expression>>,
}

pub struct ConditionalInsert {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
    pub else_: Option<Box<Expression>>,
}

pub struct MultitableInserts {
    pub expressions: Vec<Expression>,
    pub kind: String,
    pub source: Option<Box<Expression>>,
    pub leading_comments: Vec<String>,
    pub overwrite: bool,
}

pub struct OnConflict {
    pub duplicate: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
    pub action: Option<Box<Expression>>,
    pub conflict_keys: Option<Box<Expression>>,
    pub index_predicate: Option<Box<Expression>>,
    pub constraint: Option<Box<Expression>>,
    pub where_: Option<Box<Expression>>,
}

pub struct OnCondition {
    pub error: Option<Box<Expression>>,
    pub empty: Option<Box<Expression>>,
    pub null: Option<Box<Expression>>,
}

pub struct Returning {
    pub expressions: Vec<Expression>,
    pub into: Option<Box<Expression>>,
}

pub struct Introducer {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct PartitionRange {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
}

pub struct Group {
    pub expressions: Vec<Expression>,
    pub grouping_sets: Option<Box<Expression>>,
    pub cube: Option<Box<Expression>>,
    pub rollup: Option<Box<Expression>>,
    pub totals: Option<Box<Expression>>,
    pub all: Option<bool>,
}

pub struct Cube {
    pub expressions: Vec<Expression>,
}

pub struct Rollup {
    pub expressions: Vec<Expression>,
}

pub struct GroupingSets {
    pub expressions: Vec<Expression>,
}

pub struct LimitOptions {
    pub percent: Option<Box<Expression>>,
    pub rows: Option<Box<Expression>>,
    pub with_ties: Option<Box<Expression>>,
}

pub struct Lateral {
    pub this: Box<Expression>,
    pub view: Option<Box<Expression>>,
    pub outer: Option<Box<Expression>>,
    pub alias: Option<String>,
    pub alias_quoted: bool,
    pub cross_apply: Option<Box<Expression>>,
    pub ordinality: Option<Box<Expression>>,
    pub column_aliases: Vec<String>,
}

pub struct TableFromRows {
    pub this: Box<Expression>,
    pub alias: Option<String>,
    pub joins: Vec<Expression>,
    pub pivots: Option<Box<Expression>>,
    pub sample: Option<Box<Expression>>,
}

pub struct RowsFrom {
    pub expressions: Vec<Expression>,
    pub ordinality: bool,
    pub alias: Option<Box<Expression>>,
}

pub struct WithFill {
    pub from_: Option<Box<Expression>>,
    pub to: Option<Box<Expression>>,
    pub step: Option<Box<Expression>>,
    pub staleness: Option<Box<Expression>>,
    pub interpolate: Option<Box<Expression>>,
}

pub struct Property {
    pub this: Box<Expression>,
    pub value: Option<Box<Expression>>,
}

pub struct GrantPrivilege {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct AllowedValuesProperty {
    pub expressions: Vec<Expression>,
}

pub struct AlgorithmProperty {
    pub this: Box<Expression>,
}

pub struct AutoIncrementProperty {
    pub this: Box<Expression>,
}

pub struct AutoRefreshProperty {
    pub this: Box<Expression>,
}

pub struct BackupProperty {
    pub this: Box<Expression>,
}

pub struct BuildProperty {
    pub this: Box<Expression>,
}

pub struct BlockCompressionProperty {
    pub autotemp: Option<Box<Expression>>,
    pub always: Option<Box<Expression>>,
    pub default: Option<Box<Expression>>,
    pub manual: Option<Box<Expression>>,
    pub never: Option<Box<Expression>>,
}

pub struct CharacterSetProperty {
    pub this: Box<Expression>,
    pub default: Option<Box<Expression>>,
}

pub struct ChecksumProperty {
    pub on: Option<Box<Expression>>,
    pub default: Option<Box<Expression>>,
}

pub struct CollateProperty {
    pub this: Box<Expression>,
    pub default: Option<Box<Expression>>,
}

pub struct DataBlocksizeProperty {
    pub size: Option<i64>,
    pub units: Option<Box<Expression>>,
    pub minimum: Option<Box<Expression>>,
    pub maximum: Option<Box<Expression>>,
    pub default: Option<Box<Expression>>,
}

pub struct DataDeletionProperty {
    pub on: Box<Expression>,
    pub filter_column: Option<Box<Expression>>,
    pub retention_period: Option<Box<Expression>>,
}

pub struct DefinerProperty {
    pub this: Box<Expression>,
}

pub struct DistKeyProperty {
    pub this: Box<Expression>,
}

pub struct DistributedByProperty {
    pub expressions: Vec<Expression>,
    pub kind: String,
    pub buckets: Option<Box<Expression>>,
    pub order: Option<Box<Expression>>,
}

pub struct DistStyleProperty {
    pub this: Box<Expression>,
}

pub struct DuplicateKeyProperty {
    pub expressions: Vec<Expression>,
}

pub struct EngineProperty {
    pub this: Box<Expression>,
}

pub struct ToTableProperty {
    pub this: Box<Expression>,
}

pub struct ExecuteAsProperty {
    pub this: Box<Expression>,
}

pub struct ExternalProperty {
    pub this: Option<Box<Expression>>,
}

pub struct FallbackProperty {
    pub no: Option<Box<Expression>>,
    pub protection: Option<Box<Expression>>,
}

pub struct FileFormatProperty {
    pub this: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
    pub hive_format: Option<Box<Expression>>,
}

pub struct CredentialsProperty {
    pub expressions: Vec<Expression>,
}

pub struct FreespaceProperty {
    pub this: Box<Expression>,
    pub percent: Option<Box<Expression>>,
}

pub struct InheritsProperty {
    pub expressions: Vec<Expression>,
}

pub struct InputModelProperty {
    pub this: Box<Expression>,
}

pub struct OutputModelProperty {
    pub this: Box<Expression>,
}

pub struct IsolatedLoadingProperty {
    pub no: Option<Box<Expression>>,
    pub concurrent: Option<Box<Expression>>,
    pub target: Option<Box<Expression>>,
}

pub struct JournalProperty {
    pub no: Option<Box<Expression>>,
    pub dual: Option<Box<Expression>>,
    pub before: Option<Box<Expression>>,
    pub local: Option<Box<Expression>>,
    pub after: Option<Box<Expression>>,
}

pub struct LanguageProperty {
    pub this: Box<Expression>,
}

pub struct EnviromentProperty {
    pub expressions: Vec<Expression>,
}

pub struct ClusteredByProperty {
    pub expressions: Vec<Expression>,
    pub sorted_by: Option<Box<Expression>>,
    pub buckets: Option<Box<Expression>>,
}

pub struct DictProperty {
    pub this: Box<Expression>,
    pub kind: String,
    pub settings: Option<Box<Expression>>,
}

pub struct DictRange {
    pub this: Box<Expression>,
    pub min: Option<Box<Expression>>,
    pub max: Option<Box<Expression>>,
}

pub struct OnCluster {
    pub this: Box<Expression>,
}

pub struct LikeProperty {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct LocationProperty {
    pub this: Box<Expression>,
}

pub struct LockProperty {
    pub this: Box<Expression>,
}

pub struct LockingProperty {
    pub this: Option<Box<Expression>>,
    pub kind: String,
    pub for_or_in: Option<Box<Expression>>,
    pub lock_type: Option<Box<Expression>>,
    pub override_: Option<Box<Expression>>,
}

pub struct LogProperty {
    pub no: Option<Box<Expression>>,
}

pub struct MaterializedProperty {
    pub this: Option<Box<Expression>>,
}

pub struct MergeBlockRatioProperty {
    pub this: Option<Box<Expression>>,
    pub no: Option<Box<Expression>>,
    pub default: Option<Box<Expression>>,
    pub percent: Option<Box<Expression>>,
}

pub struct OnProperty {
    pub this: Box<Expression>,
}

pub struct OnCommitProperty {
    pub delete: Option<Box<Expression>>,
}

pub struct PartitionedByProperty {
    pub this: Box<Expression>,
}

pub struct PartitionByProperty {
    pub expressions: Vec<Expression>,
}

pub struct PartitionedByBucket {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct ClusterByColumnsProperty {
    pub columns: Vec<Identifier>,
}

pub struct PartitionByTruncate {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct PartitionByRangeProperty {
    pub partition_expressions: Option<Box<Expression>>,
    pub create_expressions: Option<Box<Expression>>,
}

pub struct PartitionByRangePropertyDynamic {
    pub this: Option<Box<Expression>>,
    pub start: Option<Box<Expression>>,
    pub use_start_end: bool,
    pub end: Option<Box<Expression>>,
    pub every: Option<Box<Expression>>,
}

pub struct PartitionByListProperty {
    pub partition_expressions: Option<Box<Expression>>,
    pub create_expressions: Option<Box<Expression>>,
}

pub struct PartitionList {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct Partition {
    pub expressions: Vec<Expression>,
    pub subpartition: bool,
}

pub struct RefreshTriggerProperty {
    pub method: String,
    pub kind: Option<String>,
    pub every: Option<Box<Expression>>,
    pub unit: Option<String>,
    pub starts: Option<Box<Expression>>,
}

pub struct UniqueKeyProperty {
    pub expressions: Vec<Expression>,
}

pub struct RollupProperty {
    pub expressions: Vec<RollupIndex>,
}

pub struct RollupIndex {
    pub name: Identifier,
    pub expressions: Vec<Identifier>,
}

pub struct PartitionBoundSpec {
    pub this: Option<Box<Expression>>,
    pub expression: Option<Box<Expression>>,
    pub from_expressions: Option<Box<Expression>>,
    pub to_expressions: Option<Box<Expression>>,
}

pub struct PartitionedOfProperty {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RemoteWithConnectionModelProperty {
    pub this: Box<Expression>,
}

pub struct ReturnsProperty {
    pub this: Option<Box<Expression>>,
    pub is_table: Option<Box<Expression>>,
    pub table: Option<Box<Expression>>,
    pub null: Option<Box<Expression>>,
}

pub struct RowFormatProperty {
    pub this: Box<Expression>,
}

pub struct RowFormatDelimitedProperty {
    pub fields: Option<Box<Expression>>,
    pub escaped: Option<Box<Expression>>,
    pub collection_items: Option<Box<Expression>>,
    pub map_keys: Option<Box<Expression>>,
    pub lines: Option<Box<Expression>>,
    pub null: Option<Box<Expression>>,
}

pub struct RowFormatSerdeProperty {
    pub this: Box<Expression>,
}

pub struct QueryTransform {
    pub expressions: Vec<Expression>,
    pub command_script: Option<Box<Expression>>,
    pub schema: Option<Box<Expression>>,
    pub row_format_before: Option<Box<Expression>>,
    pub record_writer: Option<Box<Expression>>,
    pub row_format_after: Option<Box<Expression>>,
    pub record_reader: Option<Box<Expression>>,
}

pub struct SampleProperty {
    pub this: Box<Expression>,
}

pub struct SecurityProperty {
    pub this: Box<Expression>,
}

pub struct SchemaCommentProperty {
    pub this: Box<Expression>,
}

pub struct SemanticView {
    pub this: Box<Expression>,
    pub metrics: Option<Box<Expression>>,
    pub dimensions: Option<Box<Expression>>,
    pub facts: Option<Box<Expression>>,
    pub where_: Option<Box<Expression>>,
}

pub struct SerdeProperties {
    pub expressions: Vec<Expression>,
    pub with_: Option<Box<Expression>>,
}

pub struct SetProperty {
    pub multi: Option<Box<Expression>>,
}

pub struct SharingProperty {
    pub this: Option<Box<Expression>>,
}

pub struct SetConfigProperty {
    pub this: Box<Expression>,
}

pub struct SettingsProperty {
    pub expressions: Vec<Expression>,
}

pub struct SortKeyProperty {
    pub this: Box<Expression>,
    pub compound: Option<Box<Expression>>,
}

pub struct SqlReadWriteProperty {
    pub this: Box<Expression>,
}

pub struct SqlSecurityProperty {
    pub this: Box<Expression>,
}

pub struct StabilityProperty {
    pub this: Box<Expression>,
}

pub struct StorageHandlerProperty {
    pub this: Box<Expression>,
}

pub struct TemporaryProperty {
    pub this: Option<Box<Expression>>,
}

pub struct Tags {
    pub expressions: Vec<Expression>,
}

pub struct TransformModelProperty {
    pub expressions: Vec<Expression>,
}

pub struct TransientProperty {
    pub this: Option<Box<Expression>>,
}

pub struct UsingTemplateProperty {
    pub this: Box<Expression>,
}

pub struct ViewAttributeProperty {
    pub this: Box<Expression>,
}

pub struct VolatileProperty {
    pub this: Option<Box<Expression>>,
}

pub struct WithDataProperty {
    pub no: Option<Box<Expression>>,
    pub statistics: Option<Box<Expression>>,
}

pub struct WithJournalTableProperty {
    pub this: Box<Expression>,
}

pub struct WithSchemaBindingProperty {
    pub this: Box<Expression>,
}

pub struct WithSystemVersioningProperty {
    pub on: Option<Box<Expression>>,
    pub this: Option<Box<Expression>>,
    pub data_consistency: Option<Box<Expression>>,
    pub retention_period: Option<Box<Expression>>,
    pub with_: Option<Box<Expression>>,
}

pub struct WithProcedureOptions {
    pub expressions: Vec<Expression>,
}

pub struct EncodeProperty {
    pub this: Box<Expression>,
    pub properties: Vec<Expression>,
    pub key: Option<Box<Expression>>,
}

pub struct IncludeProperty {
    pub this: Box<Expression>,
    pub alias: Option<String>,
    pub column_def: Option<Box<Expression>>,
}

pub struct Properties {
    pub expressions: Vec<Expression>,
}

pub struct OptionEntry {
    pub key: Identifier,
    pub value: Expression,
}

pub struct OptionsProperty {
    pub entries: Vec<OptionEntry>,
}

pub struct InputOutputFormat {
    pub input_format: Option<Box<Expression>>,
    pub output_format: Option<Box<Expression>>,
}

pub struct Reference {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
    pub options: Vec<Expression>,
}

pub struct QueryOption {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct WithTableHint {
    pub expressions: Vec<Expression>,
}

pub struct IndexTableHint {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
    pub target: Option<Box<Expression>>,
}

pub struct Get {
    pub this: Box<Expression>,
    pub target: Option<Box<Expression>>,
    pub properties: Vec<Expression>,
}

pub struct SetOperation {
    pub with_: Option<Box<Expression>>,
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub distinct: bool,
    pub by_name: Option<Box<Expression>>,
    pub side: Option<Box<Expression>>,
    pub kind: Option<String>,
    pub on: Option<Box<Expression>>,
}

pub struct Var {
    pub this: String,
}

pub struct Variadic {
    pub this: Box<Expression>,
}

pub struct Version {
    pub this: Box<Expression>,
    pub kind: String,
    pub expression: Option<Box<Expression>>,
}

pub struct Schema {
    pub this: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
}

pub struct Lock {
    pub update: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
    pub wait: Option<Box<Expression>>,
    pub key: Option<Box<Expression>>,
}

pub struct TableSample {
    pub this: Option<Box<Expression>>,
    pub sample: Option<Box<Sample>>,
    pub expressions: Vec<Expression>,
    pub method: Option<String>,
    pub bucket_numerator: Option<Box<Expression>>,
    pub bucket_denominator: Option<Box<Expression>>,
    pub bucket_field: Option<Box<Expression>>,
    pub percent: Option<Box<Expression>>,
    pub rows: Option<Box<Expression>>,
    pub size: Option<i64>,
    pub seed: Option<Box<Expression>>,
}

pub struct Tag {
    pub this: Option<Box<Expression>>,
    pub prefix: Option<Box<Expression>>,
    pub postfix: Option<Box<Expression>>,
}

pub struct UnpivotColumns {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct SessionParameter {
    pub this: Box<Expression>,
    pub kind: Option<String>,
}

pub struct PseudoType {
    pub this: Box<Expression>,
}

pub struct ObjectIdentifier {
    pub this: Box<Expression>,
}

pub struct Transaction {
    pub this: Option<Box<Expression>>,
    pub modes: Option<Box<Expression>>,
    pub mark: Option<Box<Expression>>,
}

pub struct Commit {
    pub chain: Option<Box<Expression>>,
    pub this: Option<Box<Expression>>,
    pub durability: Option<Box<Expression>>,
}

pub struct Rollback {
    pub savepoint: Option<Box<Expression>>,
    pub this: Option<Box<Expression>>,
}

pub struct AlterSession {
    pub expressions: Vec<Expression>,
    pub unset: Option<Box<Expression>>,
}

pub struct Analyze {
    pub kind: Option<String>,
    pub this: Option<Box<Expression>>,
    pub options: Vec<Expression>,
    pub mode: Option<Box<Expression>>,
    pub partition: Option<Box<Expression>>,
    pub expression: Option<Box<Expression>>,
    pub properties: Vec<Expression>,
    pub columns: Vec<String>,
}

pub struct AnalyzeStatistics {
    pub kind: String,
    pub option: Option<Box<Expression>>,
    pub this: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
}

pub struct AnalyzeHistogram {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
    pub expression: Option<Box<Expression>>,
    pub update_options: Option<Box<Expression>>,
}

pub struct AnalyzeSample {
    pub kind: String,
    pub sample: Option<Box<Expression>>,
}

pub struct AnalyzeListChainedRows {
    pub expression: Option<Box<Expression>>,
}

pub struct AnalyzeDelete {
    pub kind: Option<String>,
}

pub struct AnalyzeWith {
    pub expressions: Vec<Expression>,
}

pub struct AnalyzeValidate {
    pub kind: String,
    pub this: Option<Box<Expression>>,
    pub expression: Option<Box<Expression>>,
}

pub struct AddPartition {
    pub this: Box<Expression>,
    pub exists: bool,
    pub location: Option<Box<Expression>>,
}

pub struct AttachOption {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct DropPartition {
    pub expressions: Vec<Expression>,
    pub exists: bool,
}

pub struct ReplacePartition {
    pub expression: Box<Expression>,
    pub source: Option<Box<Expression>>,
}

pub struct DPipe {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub safe: Option<Box<Expression>>,
}

pub struct Operator {
    pub this: Box<Expression>,
    pub operator: Option<Box<Expression>>,
    pub expression: Box<Expression>,
    pub comments: Vec<String>,
}

pub struct PivotAny {
    pub this: Option<Box<Expression>>,
}

pub struct Aliases {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct AtIndex {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct FromTimeZone {
    pub this: Box<Expression>,
    pub zone: Option<Box<Expression>>,
}

pub struct FormatPhrase {
    pub this: Box<Expression>,
    pub format: String,
}

pub struct ForIn {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct TimeUnit {
    pub unit: Option<String>,
}

pub struct IntervalOp {
    pub unit: Option<String>,
    pub expression: Box<Expression>,
}

pub struct HavingMax {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub max: Option<Box<Expression>>,
}

pub struct CosineDistance {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct DotProduct {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct EuclideanDistance {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct ManhattanDistance {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct JarowinklerSimilarity {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct Booland {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct Boolor {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct ParameterizedAgg {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
    pub params: Vec<Expression>,
}

pub struct ArgMax {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub count: Option<Box<Expression>>,
}

pub struct ArgMin {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub count: Option<Box<Expression>>,
}

pub struct ApproxTopK {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
    pub counters: Option<Box<Expression>>,
}

pub struct ApproxTopKAccumulate {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct ApproxTopKCombine {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct ApproxTopKEstimate {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct ApproxTopSum {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub count: Option<Box<Expression>>,
}

pub struct ApproxQuantiles {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct Minhash {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct FarmFingerprint {
    pub expressions: Vec<Expression>,
}

pub struct Float64 {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct Transform {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct Translate {
    pub this: Box<Expression>,
    pub from_: Option<Box<Expression>>,
    pub to: Option<Box<Expression>>,
}

pub struct Grouping {
    pub expressions: Vec<Expression>,
}

pub struct GroupingId {
    pub expressions: Vec<Expression>,
}

pub struct Anonymous {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct AnonymousAggFunc {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct CombinedAggFunc {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct CombinedParameterizedAgg {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
    pub params: Vec<Expression>,
}

pub struct HashAgg {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct Hll {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct Apply {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct ToBoolean {
    pub this: Box<Expression>,
    pub safe: Option<Box<Expression>>,
}

pub struct List {
    pub expressions: Vec<Expression>,
}

pub struct ToMap {
    pub this: Box<Expression>,
}

pub struct Pad {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub fill_pattern: Option<Box<Expression>>,
    pub is_left: Option<Box<Expression>>,
}

pub struct ToChar {
    pub this: Box<Expression>,
    pub format: Option<String>,
    pub nlsparam: Option<Box<Expression>>,
    pub is_numeric: Option<Box<Expression>>,
}

pub struct StringFunc {
    pub this: Box<Expression>,
    pub zone: Option<Box<Expression>>,
}

pub struct ToNumber {
    pub this: Box<Expression>,
    pub format: Option<Box<Expression>>,
    pub nlsparam: Option<Box<Expression>>,
    pub precision: Option<Box<Expression>>,
    pub scale: Option<Box<Expression>>,
    pub safe: Option<Box<Expression>>,
    pub safe_name: Option<Box<Expression>>,
}

pub struct ToDouble {
    pub this: Box<Expression>,
    pub format: Option<String>,
    pub safe: Option<Box<Expression>>,
}

pub struct ToDecfloat {
    pub this: Box<Expression>,
    pub format: Option<String>,
}

pub struct TryToDecfloat {
    pub this: Box<Expression>,
    pub format: Option<String>,
}

pub struct ToFile {
    pub this: Box<Expression>,
    pub path: Option<Box<Expression>>,
    pub safe: Option<Box<Expression>>,
}

pub struct Columns {
    pub this: Box<Expression>,
    pub unpack: Option<Box<Expression>>,
}

pub struct ConvertToCharset {
    pub this: Box<Expression>,
    pub dest: Option<Box<Expression>>,
    pub source: Option<Box<Expression>>,
}

pub struct ConvertTimezone {
    pub source_tz: Option<Box<Expression>>,
    pub target_tz: Option<Box<Expression>>,
    pub timestamp: Option<Box<Expression>>,
    pub options: Vec<Expression>,
}

pub struct GenerateSeries {
    pub start: Option<Box<Expression>>,
    pub end: Option<Box<Expression>>,
    pub step: Option<Box<Expression>>,
    pub is_end_exclusive: Option<Box<Expression>>,
}

pub struct AIAgg {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct AIClassify {
    pub this: Box<Expression>,
    pub categories: Option<Box<Expression>>,
    pub config: Option<Box<Expression>>,
}

pub struct ArrayAll {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct ArrayAny {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct ArrayConstructCompact {
    pub expressions: Vec<Expression>,
}

pub struct StPoint {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub null: Option<Box<Expression>>,
}

pub struct StDistance {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub use_spheroid: Option<Box<Expression>>,
}

pub struct StringToArray {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
    pub null: Option<Box<Expression>>,
}

pub struct ArraySum {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct ObjectAgg {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct CastToStrType {
    pub this: Box<Expression>,
    pub to: Option<Box<Expression>>,
}

pub struct CheckJson {
    pub this: Box<Expression>,
}

pub struct CheckXml {
    pub this: Box<Expression>,
    pub disable_auto_convert: Option<Box<Expression>>,
}

pub struct TranslateCharacters {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub with_error: Option<Box<Expression>>,
}

pub struct CurrentSchemas {
    pub this: Option<Box<Expression>>,
}

pub struct CurrentDatetime {
    pub this: Option<Box<Expression>>,
}

pub struct Localtime {
    pub this: Option<Box<Expression>>,
}

pub struct Localtimestamp {
    pub this: Option<Box<Expression>>,
}

pub struct Systimestamp {
    pub this: Option<Box<Expression>>,
}

pub struct CurrentSchema {
    pub this: Option<Box<Expression>>,
}

pub struct CurrentUser {
    pub this: Option<Box<Expression>>,
}

pub struct SessionUser;

pub struct JSONPathRoot;

pub struct UtcTime {
    pub this: Option<Box<Expression>>,
}

pub struct UtcTimestamp {
    pub this: Option<Box<Expression>>,
}

pub struct TimestampFunc {
    pub this: Option<Box<Expression>>,
    pub zone: Option<Box<Expression>>,
    pub with_tz: Option<bool>,
    pub safe: Option<bool>,
}

pub struct DateBin {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
    pub zone: Option<Box<Expression>>,
    pub origin: Option<Box<Expression>>,
}

pub struct Datetime {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct DatetimeAdd {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
}

pub struct DatetimeSub {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
}

pub struct DatetimeDiff {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
}

pub struct DatetimeTrunc {
    pub this: Box<Expression>,
    pub unit: String,
    pub zone: Option<Box<Expression>>,
}

pub struct Dayname {
    pub this: Box<Expression>,
    pub abbreviated: Option<Box<Expression>>,
}

pub struct MakeInterval {
    pub year: Option<Box<Expression>>,
    pub month: Option<Box<Expression>>,
    pub week: Option<Box<Expression>>,
    pub day: Option<Box<Expression>>,
    pub hour: Option<Box<Expression>>,
    pub minute: Option<Box<Expression>>,
    pub second: Option<Box<Expression>>,
}

pub struct PreviousDay {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct Elt {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct TimestampAdd {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
}

pub struct TimestampSub {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
}

pub struct TimestampDiff {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
}

pub struct TimeSlice {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: String,
    pub kind: Option<String>,
}

pub struct TimeAdd {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
}

pub struct TimeSub {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
}

pub struct TimeDiff {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
}

pub struct TimeTrunc {
    pub this: Box<Expression>,
    pub unit: String,
    pub zone: Option<Box<Expression>>,
}

pub struct DateFromParts {
    pub year: Option<Box<Expression>>,
    pub month: Option<Box<Expression>>,
    pub day: Option<Box<Expression>>,
    pub allow_overflow: Option<Box<Expression>>,
}

pub struct TimeFromParts {
    pub hour: Option<Box<Expression>>,
    pub min: Option<Box<Expression>>,
    pub sec: Option<Box<Expression>>,
    pub nano: Option<Box<Expression>>,
    pub fractions: Option<Box<Expression>>,
    pub precision: Option<i64>,
}

pub struct DecodeCase {
    pub expressions: Vec<Expression>,
}

pub struct Decrypt {
    pub this: Box<Expression>,
    pub passphrase: Option<Box<Expression>>,
    pub aad: Option<Box<Expression>>,
    pub encryption_method: Option<Box<Expression>>,
    pub safe: Option<Box<Expression>>,
}

pub struct DecryptRaw {
    pub this: Box<Expression>,
    pub key: Option<Box<Expression>>,
    pub iv: Option<Box<Expression>>,
    pub aad: Option<Box<Expression>>,
    pub encryption_method: Option<Box<Expression>>,
    pub aead: Option<Box<Expression>>,
    pub safe: Option<Box<Expression>>,
}

pub struct Encode {
    pub this: Box<Expression>,
    pub charset: Option<Box<Expression>>,
}

pub struct Encrypt {
    pub this: Box<Expression>,
    pub passphrase: Option<Box<Expression>>,
    pub aad: Option<Box<Expression>>,
    pub encryption_method: Option<Box<Expression>>,
}

pub struct EncryptRaw {
    pub this: Box<Expression>,
    pub key: Option<Box<Expression>>,
    pub iv: Option<Box<Expression>>,
    pub aad: Option<Box<Expression>>,
    pub encryption_method: Option<Box<Expression>>,
}

pub struct EqualNull {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct ToBinary {
    pub this: Box<Expression>,
    pub format: Option<String>,
    pub safe: Option<Box<Expression>>,
}

pub struct Base64DecodeBinary {
    pub this: Box<Expression>,
    pub alphabet: Option<Box<Expression>>,
}

pub struct Base64DecodeString {
    pub this: Box<Expression>,
    pub alphabet: Option<Box<Expression>>,
}

pub struct Base64Encode {
    pub this: Box<Expression>,
    pub max_line_length: Option<Box<Expression>>,
    pub alphabet: Option<Box<Expression>>,
}

pub struct TryBase64DecodeBinary {
    pub this: Box<Expression>,
    pub alphabet: Option<Box<Expression>>,
}

pub struct TryBase64DecodeString {
    pub this: Box<Expression>,
    pub alphabet: Option<Box<Expression>>,
}

pub struct GapFill {
    pub this: Box<Expression>,
    pub ts_column: Option<Box<Expression>>,
    pub bucket_width: Option<Box<Expression>>,
    pub partitioning_columns: Option<Box<Expression>>,
    pub value_columns: Option<Box<Expression>>,
    pub origin: Option<Box<Expression>>,
    pub ignore_nulls: Option<Box<Expression>>,
}

pub struct GenerateDateArray {
    pub start: Option<Box<Expression>>,
    pub end: Option<Box<Expression>>,
    pub step: Option<Box<Expression>>,
}

pub struct GenerateTimestampArray {
    pub start: Option<Box<Expression>>,
    pub end: Option<Box<Expression>>,
    pub step: Option<Box<Expression>>,
}

pub struct GetExtract {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct Getbit {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub zero_is_msb: Option<Box<Expression>>,
}

pub struct OverflowTruncateBehavior {
    pub this: Option<Box<Expression>>,
    pub with_count: Option<Box<Expression>>,
}

pub struct HexEncode {
    pub this: Box<Expression>,
    pub case: Option<Box<Expression>>,
}

pub struct Compress {
    pub this: Box<Expression>,
    pub method: Option<String>,
}

pub struct DecompressBinary {
    pub this: Box<Expression>,
    pub method: String,
}

pub struct DecompressString {
    pub this: Box<Expression>,
    pub method: String,
}

pub struct Xor {
    pub this: Option<Box<Expression>>,
    pub expression: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
}

pub struct Nullif {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct JSON {
    pub this: Option<Box<Expression>>,
    pub with_: Option<Box<Expression>>,
    pub unique: bool,
}

pub struct JSONPath {
    pub expressions: Vec<Expression>,
    pub escape: Option<Box<Expression>>,
}

pub struct JSONPathFilter {
    pub this: Box<Expression>,
}

pub struct JSONPathKey {
    pub this: Box<Expression>,
}

pub struct JSONPathRecursive {
    pub this: Option<Box<Expression>>,
}

pub struct JSONPathScript {
    pub this: Box<Expression>,
}

pub struct JSONPathSlice {
    pub start: Option<Box<Expression>>,
    pub end: Option<Box<Expression>>,
    pub step: Option<Box<Expression>>,
}

pub struct JSONPathSelector {
    pub this: Box<Expression>,
}

pub struct JSONPathSubscript {
    pub this: Box<Expression>,
}

pub struct JSONPathUnion {
    pub expressions: Vec<Expression>,
}

pub struct Format {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct JSONKeys {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
}

pub struct JSONKeyValue {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct JSONKeysAtDepth {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
    pub mode: Option<Box<Expression>>,
}

pub struct JSONObject {
    pub expressions: Vec<Expression>,
    pub null_handling: Option<Box<Expression>>,
    pub unique_keys: Option<Box<Expression>>,
    pub return_type: Option<Box<Expression>>,
    pub encoding: Option<Box<Expression>>,
}

pub struct JSONObjectAgg {
    pub expressions: Vec<Expression>,
    pub null_handling: Option<Box<Expression>>,
    pub unique_keys: Option<Box<Expression>>,
    pub return_type: Option<Box<Expression>>,
    pub encoding: Option<Box<Expression>>,
}

pub struct JSONBObjectAgg {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct JSONArray {
    pub expressions: Vec<Expression>,
    pub null_handling: Option<Box<Expression>>,
    pub return_type: Option<Box<Expression>>,
    pub strict: Option<Box<Expression>>,
}

pub struct JSONArrayAgg {
    pub this: Box<Expression>,
    pub order: Option<Box<Expression>>,
    pub null_handling: Option<Box<Expression>>,
    pub return_type: Option<Box<Expression>>,
    pub strict: Option<Box<Expression>>,
}

pub struct JSONExists {
    pub this: Box<Expression>,
    pub path: Option<Box<Expression>>,
    pub passing: Option<Box<Expression>>,
    pub on_condition: Option<Box<Expression>>,
    pub from_dcolonqmark: Option<Box<Expression>>,
}

pub struct JSONColumnDef {
    pub this: Option<Box<Expression>>,
    pub kind: Option<String>,
    pub format_json: bool,
    pub path: Option<Box<Expression>>,
    pub nested_schema: Option<Box<Expression>>,
    pub ordinality: Option<Box<Expression>>,
}

pub struct JSONSchema {
    pub expressions: Vec<Expression>,
}

pub struct JSONSet {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct JSONStripNulls {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
    pub include_arrays: Option<Box<Expression>>,
    pub remove_empty: Option<Box<Expression>>,
}

pub struct JSONValue {
    pub this: Box<Expression>,
    pub path: Option<Box<Expression>>,
    pub returning: Option<Box<Expression>>,
    pub on_condition: Option<Box<Expression>>,
}

pub struct JSONValueArray {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct JSONRemove {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct JSONTable {
    pub this: Box<Expression>,
    pub schema: Option<Box<Expression>>,
    pub path: Option<Box<Expression>>,
    pub error_handling: Option<Box<Expression>>,
    pub empty_handling: Option<Box<Expression>>,
}

pub struct JSONType {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct ObjectInsert {
    pub this: Box<Expression>,
    pub key: Option<Box<Expression>>,
    pub value: Option<Box<Expression>>,
    pub update_flag: Option<Box<Expression>>,
}

pub struct OpenJSONColumnDef {
    pub this: Box<Expression>,
    pub kind: String,
    pub path: Option<Box<Expression>>,
    pub as_json: Option<Box<Expression>>,
    pub data_type: Option<DataType>,
}

pub struct OpenJSON {
    pub this: Box<Expression>,
    pub path: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
}

pub struct JSONBExists {
    pub this: Box<Expression>,
    pub path: Option<Box<Expression>>,
}

pub struct JSONCast {
    pub this: Box<Expression>,
    pub to: DataType,
}

pub struct JSONExtract {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub only_json_types: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
    pub variant_extract: Option<Box<Expression>>,
    pub json_query: Option<Box<Expression>>,
    pub option: Option<Box<Expression>>,
    pub quote: Option<Box<Expression>>,
    pub on_condition: Option<Box<Expression>>,
    pub requires_json: Option<Box<Expression>>,
}

pub struct JSONExtractQuote {
    pub option: Option<Box<Expression>>,
    pub scalar: Option<Box<Expression>>,
}

pub struct JSONExtractArray {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct JSONExtractScalar {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub only_json_types: Option<Box<Expression>>,
    pub expressions: Vec<Expression>,
    pub json_type: Option<Box<Expression>>,
    pub scalar_only: Option<Box<Expression>>,
}

pub struct JSONBExtractScalar {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub json_type: Option<Box<Expression>>,
}

pub struct JSONFormat {
    pub this: Option<Box<Expression>>,
    pub options: Vec<Expression>,
    pub is_json: Option<Box<Expression>>,
    pub to_json: Option<Box<Expression>>,
}

pub struct JSONArrayAppend {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct JSONArrayContains {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub json_type: Option<Box<Expression>>,
}

pub struct JSONArrayInsert {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct ParseJSON {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
    pub safe: Option<Box<Expression>>,
}

pub struct ParseUrl {
    pub this: Box<Expression>,
    pub part_to_extract: Option<Box<Expression>>,
    pub key: Option<Box<Expression>>,
    pub permissive: Option<Box<Expression>>,
}

pub struct ParseIp {
    pub this: Box<Expression>,
    pub type_: Option<Box<Expression>>,
    pub permissive: Option<Box<Expression>>,
}

pub struct ParseTime {
    pub this: Box<Expression>,
    pub format: String,
}

pub struct ParseDatetime {
    pub this: Box<Expression>,
    pub format: Option<String>,
    pub zone: Option<Box<Expression>>,
}

pub struct Map {
    pub keys: Vec<Expression>,
    pub values: Vec<Expression>,
}

pub struct MapCat {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct MapDelete {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct MapInsert {
    pub this: Box<Expression>,
    pub key: Option<Box<Expression>>,
    pub value: Option<Box<Expression>>,
    pub update_flag: Option<Box<Expression>>,
}

pub struct MapPick {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct ScopeResolution {
    pub this: Option<Box<Expression>>,
    pub expression: Box<Expression>,
}

pub struct Slice {
    pub this: Option<Box<Expression>>,
    pub expression: Option<Box<Expression>>,
    pub step: Option<Box<Expression>>,
}

pub struct VarMap {
    pub keys: Vec<Expression>,
    pub values: Vec<Expression>,
}

pub struct MatchAgainst {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
    pub modifier: Option<Box<Expression>>,
}

pub struct MD5Digest {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct Monthname {
    pub this: Box<Expression>,
    pub abbreviated: Option<Box<Expression>>,
}

pub struct Ntile {
    pub this: Option<Box<Expression>>,
}

pub struct Normalize {
    pub this: Box<Expression>,
    pub form: Option<Box<Expression>>,
    pub is_casefold: Option<Box<Expression>>,
}

pub struct Normal {
    pub this: Box<Expression>,
    pub stddev: Option<Box<Expression>>,
    pub gen: Option<Box<Expression>>,
}

pub struct Predict {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub params_struct: Option<Box<Expression>>,
}

pub struct MLTranslate {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub params_struct: Option<Box<Expression>>,
}

pub struct FeaturesAtTime {
    pub this: Box<Expression>,
    pub time: Option<Box<Expression>>,
    pub num_rows: Option<Box<Expression>>,
    pub ignore_feature_nulls: Option<Box<Expression>>,
}

pub struct GenerateEmbedding {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub params_struct: Option<Box<Expression>>,
    pub is_text: Option<Box<Expression>>,
}

pub struct MLForecast {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
    pub params_struct: Option<Box<Expression>>,
}

pub struct ModelAttribute {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct VectorSearch {
    pub this: Box<Expression>,
    pub column_to_search: Option<Box<Expression>>,
    pub query_table: Option<Box<Expression>>,
    pub query_column_to_search: Option<Box<Expression>>,
    pub top_k: Option<Box<Expression>>,
    pub distance_type: Option<Box<Expression>>,
    pub options: Vec<Expression>,
}

pub struct Quantile {
    pub this: Box<Expression>,
    pub quantile: Option<Box<Expression>>,
}

pub struct ApproxQuantile {
    pub this: Box<Expression>,
    pub quantile: Option<Box<Expression>>,
    pub accuracy: Option<Box<Expression>>,
    pub weight: Option<Box<Expression>>,
    pub error_tolerance: Option<Box<Expression>>,
}

pub struct ApproxPercentileEstimate {
    pub this: Box<Expression>,
    pub percentile: Option<Box<Expression>>,
}

pub struct Randn {
    pub this: Option<Box<Expression>>,
}

pub struct Randstr {
    pub this: Box<Expression>,
    pub generator: Option<Box<Expression>>,
}

pub struct RangeN {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
    pub each: Option<Box<Expression>>,
}

pub struct RangeBucket {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct ReadCSV {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
}

pub struct ReadParquet {
    pub expressions: Vec<Expression>,
}

pub struct Reduce {
    pub this: Box<Expression>,
    pub initial: Option<Box<Expression>>,
    pub merge: Option<Box<Expression>>,
    pub finish: Option<Box<Expression>>,
}

pub struct RegexpExtractAll {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub group: Option<Box<Expression>>,
    pub parameters: Option<Box<Expression>>,
    pub position: Option<Box<Expression>>,
    pub occurrence: Option<Box<Expression>>,
}

pub struct RegexpILike {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub flag: Option<Box<Expression>>,
}

pub struct RegexpFullMatch {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub options: Vec<Expression>,
}

pub struct RegexpInstr {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub position: Option<Box<Expression>>,
    pub occurrence: Option<Box<Expression>>,
    pub option: Option<Box<Expression>>,
    pub parameters: Option<Box<Expression>>,
    pub group: Option<Box<Expression>>,
}

pub struct RegexpSplit {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub limit: Option<Box<Expression>>,
}

pub struct RegexpCount {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub position: Option<Box<Expression>>,
    pub parameters: Option<Box<Expression>>,
}

pub struct RegrValx {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RegrValy {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RegrAvgy {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RegrAvgx {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RegrCount {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RegrIntercept {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RegrR2 {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RegrSxx {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RegrSxy {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RegrSyy {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct RegrSlope {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct SafeAdd {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct SafeDivide {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct SafeMultiply {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct SafeSubtract {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct SHA2 {
    pub this: Box<Expression>,
    pub length: Option<i64>,
}

pub struct SHA2Digest {
    pub this: Box<Expression>,
    pub length: Option<i64>,
}

pub struct SortArray {
    pub this: Box<Expression>,
    pub asc: Option<Box<Expression>>,
    pub nulls_first: Option<Box<Expression>>,
}

pub struct SplitPart {
    pub this: Box<Expression>,
    pub delimiter: Option<Box<Expression>>,
    pub part_index: Option<Box<Expression>>,
}

pub struct SubstringIndex {
    pub this: Box<Expression>,
    pub delimiter: Option<Box<Expression>>,
    pub count: Option<Box<Expression>>,
}

pub struct StandardHash {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct StrPosition {
    pub this: Box<Expression>,
    pub substr: Option<Box<Expression>>,
    pub position: Option<Box<Expression>>,
    pub occurrence: Option<Box<Expression>>,
}

pub struct Search {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub json_scope: Option<Box<Expression>>,
    pub analyzer: Option<Box<Expression>>,
    pub analyzer_options: Option<Box<Expression>>,
    pub search_mode: Option<Box<Expression>>,
}

pub struct SearchIp {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct StrToDate {
    pub this: Box<Expression>,
    pub format: Option<String>,
    pub safe: Option<Box<Expression>>,
}

pub struct StrToTime {
    pub this: Box<Expression>,
    pub format: String,
    pub zone: Option<Box<Expression>>,
    pub safe: Option<Box<Expression>>,
    pub target_type: Option<Box<Expression>>,
}

pub struct StrToUnix {
    pub this: Option<Box<Expression>>,
    pub format: Option<String>,
}

pub struct StrToMap {
    pub this: Box<Expression>,
    pub pair_delim: Option<Box<Expression>>,
    pub key_value_delim: Option<Box<Expression>>,
    pub duplicate_resolution_callback: Option<Box<Expression>>,
}

pub struct NumberToStr {
    pub this: Box<Expression>,
    pub format: String,
    pub culture: Option<Box<Expression>>,
}

pub struct FromBase {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct Stuff {
    pub this: Box<Expression>,
    pub start: Option<Box<Expression>>,
    pub length: Option<i64>,
    pub expression: Box<Expression>,
}

pub struct TimeToStr {
    pub this: Box<Expression>,
    pub format: String,
    pub culture: Option<Box<Expression>>,
    pub zone: Option<Box<Expression>>,
}

pub struct TimeStrToTime {
    pub this: Box<Expression>,
    pub zone: Option<Box<Expression>>,
}

pub struct TsOrDsAdd {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
    pub return_type: Option<Box<Expression>>,
}

pub struct TsOrDsDiff {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub unit: Option<String>,
}

pub struct TsOrDsToDate {
    pub this: Box<Expression>,
    pub format: Option<String>,
    pub safe: Option<Box<Expression>>,
}

pub struct TsOrDsToTime {
    pub this: Box<Expression>,
    pub format: Option<String>,
    pub safe: Option<Box<Expression>>,
}

pub struct Unhex {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct Uniform {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub gen: Option<Box<Expression>>,
    pub seed: Option<Box<Expression>>,
}

pub struct UnixToStr {
    pub this: Box<Expression>,
    pub format: Option<String>,
}

pub struct UnixToTime {
    pub this: Box<Expression>,
    pub scale: Option<i64>,
    pub zone: Option<Box<Expression>>,
    pub hours: Option<Box<Expression>>,
    pub minutes: Option<Box<Expression>>,
    pub format: Option<String>,
    pub target_type: Option<Box<Expression>>,
}

pub struct Uuid {
    pub this: Option<Box<Expression>>,
    pub name: Option<String>,
    pub is_string: Option<Box<Expression>>,
}

pub struct TimestampFromParts {
    pub zone: Option<Box<Expression>>,
    pub milli: Option<Box<Expression>>,
    pub this: Option<Box<Expression>>,
    pub expression: Option<Box<Expression>>,
}

pub struct TimestampTzFromParts {
    pub zone: Option<Box<Expression>>,
}

pub struct Corr {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub null_on_zero_variance: Option<Box<Expression>>,
}

pub struct WidthBucket {
    pub this: Box<Expression>,
    pub min_value: Option<Box<Expression>>,
    pub max_value: Option<Box<Expression>>,
    pub num_buckets: Option<Box<Expression>>,
    pub threshold: Option<Box<Expression>>,
}

pub struct CovarSamp {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct CovarPop {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
}

pub struct Week {
    pub this: Box<Expression>,
    pub mode: Option<Box<Expression>>,
}

pub struct XMLElement {
    pub this: Box<Expression>,
    pub expressions: Vec<Expression>,
    pub evalname: Option<Box<Expression>>,
}

pub struct XMLGet {
    pub this: Box<Expression>,
    pub expression: Box<Expression>,
    pub instance: Option<Box<Expression>>,
}

pub struct XMLTable {
    pub this: Box<Expression>,
    pub namespaces: Option<Box<Expression>>,
    pub passing: Option<Box<Expression>>,
    pub columns: Vec<Expression>,
    pub by_ref: Option<Box<Expression>>,
}

pub struct XMLKeyValueOption {
    pub this: Box<Expression>,
    pub expression: Option<Box<Expression>>,
}

pub struct Zipf {
    pub this: Box<Expression>,
    pub elementcount: Option<Box<Expression>>,
    pub gen: Option<Box<Expression>>,
}

pub struct Merge {
    pub this: Box<Expression>,
    pub using: Box<Expression>,
    pub on: Option<Box<Expression>>,
    pub using_cond: Option<Box<Expression>>,
    pub whens: Option<Box<Expression>>,
    pub with_: Option<Box<Expression>>,
    pub returning: Option<Box<Expression>>,
}

pub struct When {
    pub matched: Option<Box<Expression>>,
    pub source: Option<Box<Expression>>,
    pub condition: Option<Box<Expression>>,
    pub then: Box<Expression>,
}

pub struct Whens {
    pub expressions: Vec<Expression>,
}

pub struct NextValueFor {
    pub this: Box<Expression>,
    pub order: Option<Box<Expression>>,
}
